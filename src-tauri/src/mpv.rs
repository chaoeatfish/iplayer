//! mpv 子进程管理：启动 / 停止 / 重启
//!
//! 严格遵循 agents.md 第四节定义的启动参数。
//!
//! 无残留进程保证：通过 Windows **Job Object（KILL_ON_JOB_CLOSE）** 将 mpv 放入作业对象，
//! 无论 iplayer 正常退出（窗口关闭 → `stop()`）还是被强杀（Ctrl+C 等），
//! 只要本进程的 Job 句柄被系统回收，mpv 都会随之终止，不会成为孤儿进程。

use std::os::windows::io::AsRawHandle;
use std::process::{Child, Command, Stdio};
use std::sync::Mutex;

use windows_sys::Win32::Foundation::{CloseHandle, HANDLE};
use windows_sys::Win32::System::JobObjects::{
    AssignProcessToJobObject, CreateJobObjectW, SetInformationJobObject,
    JobObjectExtendedLimitInformation, JOBOBJECT_EXTENDED_LIMIT_INFORMATION,
    JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
};

/// mpv 启动参数 —— 严格遵循 agents.md 第四节
pub const MPV_ARGS: &[&str] = &[
    "--idle=yes",                               // 无文件时保持进程
    "--input-ipc-server=\\\\.\\pipe\\mpv-pipe", // Windows Named Pipe
    "--no-terminal",                            // 无控制台输出
    "--really-quiet",                           // 抑制所有日志
    "--keep-open=yes",                          // 播放结束不退出
    "--osd-level=0",                            // 禁用 OSD（UI 由前端处理）
    "--hwdec=auto",                             // 硬件解码
    "--vo=gpu",                                 // GPU 渲染
    "--cursor-autohide=always",                 // 视频区域内自动隐藏鼠标
    "--no-input-default-bindings",              // 禁用 mpv 默认快捷键（前端接管）
    "--title=Video",                            // 视频窗口标题
];

/// 创建一个带 KILL_ON_JOB_CLOSE 的 Job Object（失败返回 None）
fn create_kill_on_close_job() -> Option<HANDLE> {
    let job = unsafe { CreateJobObjectW(std::ptr::null(), std::ptr::null()) };
    if job.is_null() {
        return None;
    }

    let mut info: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = unsafe { std::mem::zeroed() };
    info.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;

    let ok = unsafe {
        SetInformationJobObject(
            job,
            JobObjectExtendedLimitInformation,
            (&info as *const JOBOBJECT_EXTENDED_LIMIT_INFORMATION).cast(),
            std::mem::size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
        )
    };
    if ok == 0 {
        unsafe { CloseHandle(job) };
        return None;
    }
    Some(job)
}

/// mpv 子进程管理器（子进程句柄 + Job Object 句柄成对管理）
pub struct MpvProcess {
    inner: Mutex<Option<(Child, HANDLE)>>,
}

// HANDLE（裸指针）被封装在 Mutex 中，访问受互斥保护，故声明为线程安全。
// 与 ipc::Pipe 的处理方式一致。
unsafe impl Send for MpvProcess {}
unsafe impl Sync for MpvProcess {}

impl MpvProcess {
    pub fn new() -> Self {
        Self {
            inner: Mutex::new(None),
        }
    }

    /// 是否正在运行（探测退出状态并清理已退出的句柄）
    pub fn is_running(&self) -> bool {
        let mut guard = self.inner.lock().unwrap();
        match guard.as_mut() {
            Some((child, _)) => match child.try_wait() {
                Ok(Some(_)) => {
                    // 进程已退出：关闭 Job 句柄并清理
                    let (_, job) = guard.take().unwrap();
                    unsafe { CloseHandle(job) };
                    false
                }
                Ok(None) => true,
                Err(_) => true,
            },
            None => false,
        }
    }

    /// 启动 mpv（幂等：已在运行则直接返回）
    pub fn start(&self) -> Result<(), String> {
        if self.is_running() {
            return Ok(());
        }

        // 1. 创建 Job Object（KILL_ON_JOB_CLOSE）
        let job = create_kill_on_close_job()
            .ok_or_else(|| format!("创建 Job Object 失败: {}", std::io::Error::last_os_error()))?;

        // 2. 启动 mpv
        let exe = resolve_mpv_exe().map_err(|e| {
            unsafe { CloseHandle(job) };
            e
        })?;
        let mut cmd = Command::new(&exe);
        cmd.args(MPV_ARGS);
        cmd.stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        let child = cmd.spawn().map_err(|e| {
            unsafe { CloseHandle(job) };
            format!("启动 mpv 失败: {e}")
        })?;

        // 3. 将 mpv 加入 Job：失败则终止 mpv 并返回错误，避免无保护地运行
        let ok = unsafe { AssignProcessToJobObject(job, child.as_raw_handle() as HANDLE) };
        if ok == 0 {
            let mut child = child;
            let _ = child.kill();
            let _ = child.wait();
            unsafe { CloseHandle(job) };
            return Err(format!("将 mpv 加入 Job Object 失败: {}", std::io::Error::last_os_error()));
        }

        *self.inner.lock().unwrap() = Some((child, job));
        Ok(())
    }

    /// 停止 mpv（kill + wait，随后关闭 Job 句柄）
    pub fn stop(&self) {
        let mut guard = self.inner.lock().unwrap();
        if let Some((mut child, job)) = guard.take() {
            let _ = child.kill();
            let _ = child.wait();
            unsafe { CloseHandle(job) };
        }
    }

    /// 重启 mpv
    pub fn restart(&self) -> Result<(), String> {
        self.stop();
        self.start()
    }
}

/// 定位 mpv 可执行文件（依次尝试）：
/// 1. 环境变量 `IPLAYER_MPV_PATH`（显式指定 mpv.exe）
/// 2. 便携模式：与主程序同目录的 `mpv\mpv.exe` 或 `mpv.exe`（免安装版自带）
/// 3. PATH 中的 `mpv`
fn resolve_mpv_exe() -> Result<String, String> {
    if let Ok(p) = std::env::var("IPLAYER_MPV_PATH") {
        let p = p.trim();
        if !p.is_empty() {
            return Ok(p.to_string());
        }
    }

    if let Some(exe) = bundled_mpv_exe() {
        return Ok(exe);
    }

    if command_on_path("mpv") {
        return Ok("mpv".to_string());
    }

    Err("未找到 mpv：请安装 mpv 并加入 PATH，或设置环境变量 IPLAYER_MPV_PATH 指向 mpv.exe".to_string())
}

/// 便携模式：查找主程序同目录下的 mpv（`mpv\mpv.exe` 或 `mpv.exe`）
fn bundled_mpv_exe() -> Option<String> {
    let exe = std::env::current_exe().ok()?;
    let dir = exe.parent()?;
    let candidates = [dir.join("mpv").join("mpv.exe"), dir.join("mpv.exe")];
    candidates
        .iter()
        .find(|c| c.is_file())
        .map(|c| c.to_string_lossy().into_owned())
}

/// 检查命令是否在 PATH 中可执行
fn command_on_path(name: &str) -> bool {
    Command::new(name)
        .arg("--version")
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map_or(false, |s| s.success())
}
