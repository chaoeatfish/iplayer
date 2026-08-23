use egui::{Context, Key};

use crate::player::state::PlayerState;

/// 键盘快捷键产生的用户操作
pub enum ShortcutAction {
    None,
    OpenFile,
    ToggleFullscreen,
    ExitFullscreen,
}

pub fn handle_shortcuts(ctx: &Context, state: &PlayerState) -> ShortcutAction {
    let mut action = ShortcutAction::None;

    ctx.input(|i| {
        if i.key_pressed(Key::Space) {
            if state.is_eof() {
                let _ = state.replay();
            } else {
                let _ = state.toggle_pause();
            }
        }
        if i.key_pressed(Key::ArrowRight) {
            let delta = if i.modifiers.shift { 30.0 } else { 5.0 };
            let _ = state.seek_relative(delta);
        }
        if i.key_pressed(Key::ArrowLeft) {
            let delta = if i.modifiers.shift { -30.0 } else { -5.0 };
            let _ = state.seek_relative(delta);
        }
        if i.key_pressed(Key::ArrowUp) {
            let vol = state.get_volume().unwrap_or(80.0);
            let _ = state.set_volume((vol + 5.0).min(100.0));
        }
        if i.key_pressed(Key::ArrowDown) {
            let vol = state.get_volume().unwrap_or(80.0);
            let _ = state.set_volume((vol - 5.0).max(0.0));
        }
        if i.key_pressed(Key::M) {
            let _ = state.toggle_mute();
        }
        if i.key_pressed(Key::O) {
            action = ShortcutAction::OpenFile;
        }
        // F 键：切换全屏（AGENTS.md 验收标准）
        if i.key_pressed(Key::F) {
            action = ShortcutAction::ToggleFullscreen;
        }
        // Esc 键：退出全屏（AGENTS.md 验收标准）
        if i.key_pressed(Key::Escape) {
            action = ShortcutAction::ExitFullscreen;
        }
    });

    action
}
