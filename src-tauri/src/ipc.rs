//! Windows Named Pipe 客户端 —— 连接 mpv 的 `--input-ipc-server`
//!
//! 直接使用 Win32 API（CreateFileW / WaitNamedPipeW / ReadFile / WriteFile），
//! 与 mpv 建立的命名管道 `\\.\pipe\mpv-pipe` 进行全双工字节流通信。
//!
//! 读写分离设计：
//! - `write_handle` 锁：命令发送线程使用（短时持锁）
//! - `read_handle` 锁：读取线程长期阻塞在 `ReadFile` 上
//! 二者互不阻塞，避免发送命令与事件读取互相卡死。

use std::io;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use windows_sys::Win32::Foundation::{
    CloseHandle, GENERIC_READ, GENERIC_WRITE, HANDLE, INVALID_HANDLE_VALUE,
};
use windows_sys::Win32::Storage::FileSystem::{CreateFileW, ReadFile, WriteFile, OPEN_EXISTING};
use windows_sys::Win32::System::Pipes::WaitNamedPipeW;

/// mpv IPC 命名管道名（须与 mpv.rs 中 `--input-ipc-server` 一致）
pub const PIPE_NAME: &str = r"\\.\pipe\mpv-pipe";

const CONNECT_TIMEOUT: Duration = Duration::from_secs(5);
const CONNECT_RETRY_DELAY: Duration = Duration::from_millis(100);
const WAIT_PIPE_TIMEOUT_MS: u32 = 5000;

pub struct Pipe {
    write_handle: Mutex<HANDLE>,
    read_handle: Mutex<HANDLE>,
}

// HANDLE 是指针类型，这里封装为可跨线程共享的管道客户端
unsafe impl Send for Pipe {}
unsafe impl Sync for Pipe {}

impl Pipe {
    /// 连接 mpv 的命名管道，带重试（等待 mpv 就绪）
    #[allow(unused_assignments)]
    pub fn connect() -> io::Result<Self> {
        let deadline = Instant::now() + CONNECT_TIMEOUT;
        let mut last_err: Option<io::Error> = None;

        while Instant::now() < deadline {
            match unsafe { open_pipe() } {
                Ok(handle) => {
                    return Ok(Self {
                        write_handle: Mutex::new(handle),
                        read_handle: Mutex::new(handle),
                    });
                }
                Err(e) => last_err = Some(e),
            }
            std::thread::sleep(CONNECT_RETRY_DELAY);
        }

        Err(last_err.unwrap_or_else(|| {
            io::Error::new(io::ErrorKind::NotFound, "无法连接 mpv IPC 管道")
        }))
    }

    /// 写入原始字节（阻塞）
    pub fn write_all(&self, data: &[u8]) -> io::Result<()> {
        let handle = *self.write_handle.lock().unwrap();
        if handle == INVALID_HANDLE_VALUE {
            return Err(io::Error::new(io::ErrorKind::NotConnected, "管道未连接"));
        }

        let mut written: u32 = 0;
        let ok = unsafe {
            WriteFile(
                handle,
                data.as_ptr(),
                data.len() as u32,
                &mut written,
                std::ptr::null_mut(),
            )
        };
        if ok == 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(())
    }

    /// 阻塞读取一行（以 `\n` 结尾）。管道关闭时返回 `Ok(None)`。
    pub fn read_line(&self) -> io::Result<Option<String>> {
        let handle = *self.read_handle.lock().unwrap();
        if handle == INVALID_HANDLE_VALUE {
            return Ok(None);
        }

        let mut line: Vec<u8> = Vec::new();
        let mut byte: [u8; 1] = [0];
        loop {
            let mut nread: u32 = 0;
            let ok = unsafe {
                ReadFile(
                    handle,
                    byte.as_mut_ptr(),
                    1,
                    &mut nread,
                    std::ptr::null_mut(),
                )
            };
            if ok == 0 {
                let err = io::Error::last_os_error();
                // ERROR_BROKEN_PIPE(109) / ERROR_NO_DATA(232) / ERROR_PIPE_NOT_CONNECTED(233)
                if matches!(err.raw_os_error(), Some(109 | 232 | 233)) {
                    return Ok(None);
                }
                return Err(err);
            }
            if nread == 0 {
                return Ok(Some(String::from_utf8_lossy(&line).into_owned()));
            }
            if byte[0] == b'\n' {
                break;
            }
            line.push(byte[0]);
        }
        Ok(Some(String::from_utf8_lossy(&line).into_owned()))
    }

    /// 关闭管道并释放句柄（须先停止 mpv，等待读取线程退出）
    pub fn close(&self) {
        let mut w = self.write_handle.lock().unwrap();
        let mut r = self.read_handle.lock().unwrap();
        if *w != INVALID_HANDLE_VALUE {
            unsafe { CloseHandle(*w) };
            *w = INVALID_HANDLE_VALUE;
            *r = INVALID_HANDLE_VALUE;
        }
    }
}

/// 等待 mpv 创建管道并打开读写句柄
unsafe fn open_pipe() -> io::Result<HANDLE> {
    let wide: Vec<u16> = PIPE_NAME.encode_utf16().chain(Some(0)).collect();

    // 等待管道可用（阻塞，带超时）
    if unsafe { WaitNamedPipeW(wide.as_ptr(), WAIT_PIPE_TIMEOUT_MS) } == 0 {
        return Err(io::Error::last_os_error());
    }

    let handle = unsafe {
        CreateFileW(
            wide.as_ptr(),                        // PCWSTR = *const u16
            GENERIC_READ | GENERIC_WRITE,         // u32
            0,                                    // dwShareMode
            std::ptr::null(),                     // lpSecurityAttributes
            OPEN_EXISTING as u32,                 // dwCreationDisposition
            0,                                    // dwFlagsAndAttributes
            std::ptr::null_mut(),                 // hTemplateFile
        )
    };

    if handle == INVALID_HANDLE_VALUE {
        return Err(io::Error::last_os_error());
    }
    Ok(handle)
}
