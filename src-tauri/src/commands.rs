//! Tauri invoke 命令：播放控制、文件加载、全屏、状态查询
//!
//! 与 mpv 的通信基于 agents.md 第五节定义的 IPC 协议：
//! - 命令：`{ "command": [...], "request_id": N }`（换行结尾）
//! - 响应：`{ "request_id": N, "error": "success", "data": ... }`
//! - 事件：`{ "event": "property-change", "name": ..., "data": ... }`

use std::io;
use std::sync::atomic::Ordering;
use std::sync::{mpsc, Arc};
use std::time::Duration;

use serde_json::{json, Value};
use tauri::{AppHandle, Emitter, Manager, State};

use crate::ipc::Pipe;
use crate::AppState;

/// 必须监听的属性（agents.md 第五节）
const OBSERVED_PROPS: &[&str] = &[
    "time-pos",
    "duration",
    "pause",
    "volume",
    "mute",
    "eof-reached",
    "path",
    "track-list",
];

const RESPONSE_TIMEOUT: Duration = Duration::from_secs(2);

/* ===================== 内部辅助 ===================== */

/// 取管道客户端（短暂持锁克隆 Arc，随后释放 state 锁）
fn with_pipe<R>(
    state: &State<AppState>,
    f: impl FnOnce(&Pipe) -> io::Result<R>,
) -> Result<R, String> {
    let pipe = {
        let guard = state.pipe.lock().map_err(|_| "IPC 锁获取失败".to_string())?;
        guard
            .as_ref()
            .ok_or_else(|| "mpv 尚未连接，请先执行 start".to_string())?
            .clone()
    };
    f(&pipe).map_err(|e| e.to_string())
}

/// 发送命令（fire-and-forget，不等待响应）
fn send_no_response(state: &State<AppState>, command: Value) -> Result<(), String> {
    let msg = json!({ "command": command });
    let mut line = serde_json::to_string(&msg).map_err(|e| e.to_string())?;
    line.push('\n');
    with_pipe(state, |p| p.write_all(line.as_bytes()))
}

/// 发送命令并等待带 request_id 的响应
fn send_with_response(
    state: &State<AppState>,
    command: Value,
    timeout: Duration,
) -> Result<Value, String> {
    let id = state.next_request_id.fetch_add(1, Ordering::SeqCst);
    let (tx, rx) = mpsc::channel();
    state.pending.lock().unwrap().insert(id, tx);

    let msg = json!({ "command": command, "request_id": id });
    let mut line = serde_json::to_string(&msg).map_err(|e| e.to_string())?;
    line.push('\n');

    let write_result = with_pipe(state, |p| p.write_all(line.as_bytes()));
    if let Err(e) = write_result {
        state.pending.lock().unwrap().remove(&id);
        return Err(e);
    }

    let resp = rx
        .recv_timeout(timeout)
        .map_err(|_| format!("等待 mpv 响应超时（命令: {command}）"))?;
    state.pending.lock().unwrap().remove(&id);
    Ok(resp)
}

/// 读取线程：解析 mpv 推送的 JSON 行，分发响应 / 转发事件到前端
fn spawn_reader(app: AppHandle) {
    std::thread::spawn(move || loop {
        // 短暂持锁克隆 Arc，随后释放 state 锁；
        // 真正的阻塞发生在 Pipe 内部 read_handle 锁上。
        let pipe = {
            let state = app.state::<AppState>();
            let guard = state.pipe.lock().unwrap();
            match guard.as_ref() {
                Some(p) => p.clone(),
                None => break,
            }
        };

        let line = match pipe.read_line() {
            Ok(Some(line)) => line,
            Ok(None) => break, // 管道关闭（mpv 退出）
            Err(_) => break,
        };

        let value: Value = match serde_json::from_str(&line) {
            Ok(v) => v,
            Err(_) => continue, // 空行 / 心跳等非 JSON 内容
        };

        if let Some(id) = value.get("request_id").and_then(Value::as_i64) {
            // —— 命令响应：投递给等待中的 sender ——
            let tx = {
                let state = app.state::<AppState>();
                let mut guard = state.pending.lock().unwrap();
                guard.remove(&(id as i32))
            };
            if let Some(tx) = tx {
                let _ = tx.send(value);
            }
        } else if let Some(event) = value.get("event").and_then(Value::as_str) {
            // —— mpv 主动推送事件 ——
            match event {
                "property-change" => {
                    let name = value.get("name").and_then(Value::as_str).unwrap_or("");
                    let data = value.get("data").cloned().unwrap_or(Value::Null);
                    let _ = app.emit(
                        "mpv:property-change",
                        json!({ "name": name, "data": data }),
                    );
                }
                // 生命周期事件（供前端提示用）
                "start-file" | "file-loaded" | "eof" | "idle" | "shutdown" => {
                    let _ = app.emit("mpv:event", json!({ "event": event }));
                }
                _ => {}
            }
        }
    });
}

fn emit_fullscreen(app: &AppHandle, fs: bool) {
    let _ = app.emit("mpv:fullscreen", fs);
}

/* ===================== 进程生命周期 ===================== */

/// 启动 mpv + 连接 Named Pipe + 注册属性观察（幂等）
#[tauri::command]
pub fn start(app: AppHandle, state: State<AppState>) -> Result<(), String> {
    {
        let guard = state.pipe.lock().unwrap();
        if guard.is_some() {
            return Ok(()); // 已连接
        }
    }

    state.mpv.start()?;
    let pipe = crate::ipc::Pipe::connect().map_err(|e| format!("连接 mpv IPC 失败: {e}"))?;
    *state.pipe.lock().unwrap() = Some(Arc::new(pipe));

    // 注册属性观察
    for (idx, prop) in OBSERVED_PROPS.iter().enumerate() {
        let _ = send_no_response(&state, json!(["observe_property", idx + 1, prop]));
    }

    // 启动读取线程
    spawn_reader(app);

    Ok(())
}

/// 停止 mpv 并断开 IPC
#[tauri::command]
pub fn stop(state: State<AppState>) -> Result<(), String> {
    state.mpv.stop();
    if let Some(pipe) = state.pipe.lock().unwrap().take() {
        pipe.close();
    }
    Ok(())
}

/// 重启 mpv
#[tauri::command]
pub fn restart(app: AppHandle, state: State<AppState>) -> Result<(), String> {
    // 停止并断开旧连接
    state.mpv.stop();
    if let Some(pipe) = state.pipe.lock().unwrap().take() {
        pipe.close();
    }
    // 重新启动（幂等）
    start(app, state)
}

/* ===================== 文件 ===================== */

/// 原生文件对话框（返回路径；加载由前端 `open_file` 完成）
#[tauri::command]
pub async fn open_file_dialog() -> Result<Option<String>, String> {
    let file = rfd::AsyncFileDialog::new()
        .set_title("选择视频文件")
        .add_filter(
            "媒体文件",
            &[
                "mp4", "mkv", "avi", "webm", "mov", "flv", "wmv", "ts", "m4v", "mpg", "mpeg",
                "3gp", "ogv", "rmvb",
            ],
        )
        .add_filter("所有文件", &["*"])
        .pick_file()
        .await
        .ok_or_else(|| "未选择文件".to_string())?;

    Ok(Some(file.path().to_string_lossy().into_owned()))
}

/// 加载视频文件
#[tauri::command]
pub fn open_file(path: String, state: State<AppState>) -> Result<(), String> {
    send_no_response(&state, json!(["loadfile", path, "replace"]))
}

/// 加载字幕文件
#[tauri::command]
pub fn open_subtitle(path: String, state: State<AppState>) -> Result<(), String> {
    send_no_response(&state, json!(["sub-add", path, "select"]))
}

/* ===================== 播放控制 ===================== */

#[tauri::command]
pub fn toggle_pause(state: State<AppState>) -> Result<(), String> {
    let resp = send_with_response(&state, json!(["get_property", "pause"]), RESPONSE_TIMEOUT)?;
    let current = resp.get("data").and_then(Value::as_bool).unwrap_or(true);
    send_no_response(&state, json!(["set_property", "pause", !current]))
}

#[tauri::command]
pub fn play(state: State<AppState>) -> Result<(), String> {
    send_no_response(&state, json!(["set_property", "pause", false]))
}

#[tauri::command]
pub fn pause(state: State<AppState>) -> Result<(), String> {
    send_no_response(&state, json!(["set_property", "pause", true]))
}

#[tauri::command]
pub fn stop_playback(state: State<AppState>) -> Result<(), String> {
    send_no_response(&state, json!(["stop"]))
}

/// 绝对跳转（秒）
#[tauri::command]
pub fn seek(seconds: f64, state: State<AppState>) -> Result<(), String> {
    send_no_response(&state, json!(["set_property", "time-pos", seconds]))
}

/// 相对跳转（秒，正数前进 / 负数后退）
#[tauri::command]
pub fn seek_by(delta: f64, state: State<AppState>) -> Result<(), String> {
    send_no_response(&state, json!(["seek", delta, "relative"]))
}

#[tauri::command]
pub fn set_volume(volume: f64, state: State<AppState>) -> Result<(), String> {
    send_no_response(&state, json!(["set_property", "volume", volume]))
}

#[tauri::command]
pub fn toggle_mute(state: State<AppState>) -> Result<(), String> {
    let resp = send_with_response(&state, json!(["get_property", "mute"]), RESPONSE_TIMEOUT)?;
    let current = resp.get("data").and_then(Value::as_bool).unwrap_or(false);
    send_no_response(&state, json!(["set_property", "mute", !current]))
}

/* ===================== 全屏 ===================== */

#[tauri::command]
pub fn toggle_fullscreen(app: AppHandle) -> Result<(), String> {
    let Some(window) = app.get_webview_window("main") else {
        return Ok(());
    };
    let next = !window.is_fullscreen().unwrap_or(false);
    window.set_fullscreen(next).map_err(|e| e.to_string())?;
    emit_fullscreen(&app, next);
    Ok(())
}

#[tauri::command]
pub fn exit_fullscreen(app: AppHandle) -> Result<(), String> {
    let Some(window) = app.get_webview_window("main") else {
        return Ok(());
    };
    window.set_fullscreen(false).map_err(|e| e.to_string())?;
    emit_fullscreen(&app, false);
    Ok(())
}

/* ===================== 状态查询 ===================== */

/// 一次性拉取所有监听属性的当前值
#[tauri::command]
pub fn get_initial_state(state: State<AppState>) -> Result<Value, String> {
    let mut map = serde_json::Map::new();
    for prop in OBSERVED_PROPS {
        let data = match send_with_response(
            &state,
            json!(["get_property", prop]),
            RESPONSE_TIMEOUT,
        ) {
            Ok(resp) => resp.get("data").cloned().unwrap_or(Value::Null),
            Err(_) => Value::Null,
        };
        map.insert((*prop).to_string(), data);
    }
    Ok(Value::Object(map))
}

/// 通用属性查询
#[tauri::command]
pub fn get_property(name: String, state: State<AppState>) -> Result<Value, String> {
    let resp = send_with_response(&state, json!(["get_property", name]), RESPONSE_TIMEOUT)?;
    Ok(resp.get("data").cloned().unwrap_or(Value::Null))
}
