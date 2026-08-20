//! iplayer —— Tauri v2 应用装配与全局状态
//!
//! 架构：Rust 端管理 mpv 子进程 + Windows Named Pipe IPC，
//! 前端通过 Tauri invoke 下发命令，Rust 通过事件推送 mpv 状态变化。

mod commands;
mod ipc;
mod mpv;

use std::collections::HashMap;
use std::sync::atomic::AtomicI32;
use std::sync::{mpsc, Arc, Mutex};

use serde_json::Value;
use tauri::{Manager, WindowEvent};

/// 全局共享状态
pub struct AppState {
    /// mpv 子进程管理
    pub mpv: mpv::MpvProcess,
    /// Named Pipe 客户端（`Arc` 以便读取线程与命令线程共享）
    pub pipe: Mutex<Option<Arc<ipc::Pipe>>>,
    /// 待响应的命令（request_id -> channel sender）
    pub pending: Mutex<HashMap<i32, mpsc::Sender<Value>>>,
    /// 递增的命令 id
    pub next_request_id: AtomicI32,
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let state = AppState {
        mpv: mpv::MpvProcess::new(),
        pipe: Mutex::new(None),
        pending: Mutex::new(HashMap::new()),
        next_request_id: AtomicI32::new(1),
    };

    tauri::Builder::default()
        .manage(state)
        .invoke_handler(tauri::generate_handler![
            commands::start,
            commands::stop,
            commands::restart,
            commands::open_file_dialog,
            commands::open_file,
            commands::open_subtitle,
            commands::toggle_pause,
            commands::play,
            commands::pause,
            commands::stop_playback,
            commands::seek,
            commands::seek_by,
            commands::set_volume,
            commands::toggle_mute,
            commands::toggle_fullscreen,
            commands::exit_fullscreen,
            commands::get_initial_state,
            commands::get_property,
        ])
        .setup(|app| {
            // 窗口关闭时清理 mpv 子进程，避免残留（验收标准 8）
            let handle = app.handle().clone();
            if let Some(window) = app.get_webview_window("main") {
                window.on_window_event(move |event| {
                    if let WindowEvent::CloseRequested { .. } = event {
                        let state = handle.state::<AppState>();
                        state.mpv.stop();
                        let pipe = {
                            let mut guard = state.pipe.lock().unwrap();
                            guard.take()
                        };
                        if let Some(pipe) = pipe {
                            pipe.close();
                        }
                    }
                });
            }
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("iplayer 启动失败");
}
