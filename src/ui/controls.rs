use egui::{Button, Color32, FontId, Pos2, Rect, RichText, Sense, Stroke, Ui, Vec2};

use crate::app::ThemeColors;
use crate::player::state::PlayerState;

pub struct PlaybackInfo {
    pub is_paused: bool,
    pub is_eof: bool,
    pub position: f64,
    pub duration: f64,
    pub volume: f64,
    pub muted: bool,
    pub has_video: bool,
    pub filename: Option<String>,
}

#[derive(Default)]
pub struct ControlActions {
    pub open_file: bool,
    pub stop: bool,
    pub replay: bool,
}

pub struct ControlsWidget;

/// 透明无边框按钮
fn flat_btn(ui: &mut Ui, text: &str, color: Color32, width: f32) -> egui::Response {
    ui.add_sized(
        [width, 22.0],
        Button::new(
            RichText::new(text)
                .font(FontId::proportional(11.0))
                .color(color),
        )
        .fill(Color32::TRANSPARENT)
        .stroke(Stroke::NONE),
    )
}

/// 自绘进度条，占满给定宽度
/// 返回 Some(pos) 仅在拖拽结束（松手）或单击时，避免拖拽过程中疯狂发 seek
fn show_progress_bar(
    ui: &mut Ui,
    position: f64,
    duration: f64,
    width: f32,
    colors: &ThemeColors,
) -> Option<f64> {
    let bar_h = 4.0;
    let hit_h = 18.0;
    let id = ui.id().with("progress_bar");
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, hit_h), Sense::click_and_drag());

    let track = Rect::from_center_size(rect.center(), Vec2::new(rect.width(), bar_h));

    // 计算当前显示位置：拖拽中用指针位置，否则用播放位置
    let display_ratio = if response.dragged() {
        // 拖拽中：用指针位置计算，存入 egui memory
        if let Some(pointer) = response.interact_pointer_pos() {
            let r = ((pointer.x - track.min.x) / track.width()).clamp(0.0, 1.0) as f64;
            ui.ctx().data_mut(|d| d.insert_temp(id, r));
            r
        } else {
            ui.ctx().data_mut(|d| d.get_temp::<f64>(id).unwrap_or(0.0))
        }
    } else if response.clicked() {
        // 单击：立即跳转
        if let Some(pointer) = response.interact_pointer_pos() {
            let r = ((pointer.x - track.min.x) / track.width()).clamp(0.0, 1.0) as f64;
            return Some(r * duration);
        }
        position / duration.max(0.001)
    } else {
        // 正常播放：清除拖拽缓存，用播放位置
        ui.ctx().data_mut(|d| d.remove_temp::<f64>(id));
        if duration > 0.0 { (position / duration).clamp(0.0, 1.0) } else { 0.0 }
    };

    // 轨道
    ui.painter()
        .rect_filled(track, bar_h / 2.0, colors.control_bg);

    // 填充
    let fill_w = track.width() * display_ratio as f32;
    if fill_w > 0.5 {
        let fill = Rect::from_min_size(track.min, Vec2::new(fill_w, track.height()));
        ui.painter()
            .rect_filled(fill, bar_h / 2.0, colors.accent);
    }

    // 拖拽/悬停时显示手柄
    if response.hovered() || response.dragged() {
        let handle_x = track.min.x + fill_w;
        ui.painter()
            .circle_filled(Pos2::new(handle_x, track.center().y), 5.0, colors.accent);
    }

    // 拖拽松手时才发送 seek（通过检测：之前在拖拽，现在指针释放）
    if !response.dragged() && response.changed() && ui.input(|i| i.pointer.any_released()) {
        if let Some(r) = ui.ctx().data_mut(|d| d.get_temp::<f64>(id)) {
            ui.ctx().data_mut(|d| d.remove_temp::<f64>(id));
            return Some(r * duration);
        }
    }

    None
}

impl ControlsWidget {
    pub fn show(
        ui: &mut Ui,
        state: &PlayerState,
        info: &PlaybackInfo,
        colors: &ThemeColors,
    ) -> ControlActions {
        let mut actions = ControlActions::default();

        // ── 第一行：进度条（全宽） ──
        ui.horizontal(|ui| {
            // 计算显示时间（拖拽中显示拖拽位置，否则显示播放位置）
            let bar_id = ui.id().with("progress_bar");
            let display_pos = ui.ctx().data_mut(|d| {
                d.get_temp::<f64>(bar_id)
                    .map(|r| r * info.duration)
                    .unwrap_or(info.position)
            });

            // 当前时间
            ui.label(
                RichText::new(format_time(display_pos))
                    .font(FontId::monospace(11.0))
                    .color(colors.text_muted),
            );
            ui.add_space(8.0);

            // 进度条
            let time_label_w = 56.0;
            let bar_w = (ui.available_width() - time_label_w - 8.0).max(80.0);
            let new_pos = show_progress_bar(ui, info.position, info.duration, bar_w, colors);
            if let Some(pos) = new_pos {
                let _ = state.seek(pos);
            }

            ui.add_space(8.0);
            // 总时长
            ui.label(
                RichText::new(format_time(info.duration))
                    .font(FontId::monospace(11.0))
                    .color(colors.text_muted),
            );
        });

        // ── 第二行：控件按钮 ──
        ui.horizontal(|ui| {
            // Open
            if flat_btn(ui, "Open", colors.text_muted, 50.0)
                .on_hover_text("Open file (O)")
                .clicked()
            {
                actions.open_file = true;
            }

            ui.add_space(12.0);

            // Play / Pause / Replay
            let play_text = if info.is_eof {
                "R" // 播放结束，显示重播图标
            } else if info.is_paused {
                ">"
            } else {
                "||"
            };
            let play_hint = if info.is_eof {
                "Replay (Space)"
            } else {
                "Play / Pause (Space)"
            };
            if flat_btn(ui, play_text, colors.accent, 24.0)
                .on_hover_text(play_hint)
                .clicked()
            {
                if info.is_eof {
                    actions.replay = true;
                } else {
                    let _ = state.toggle_pause();
                }
            }

            // Stop
            if info.has_video {
                if flat_btn(ui, "[]", colors.text_muted, 24.0)
                    .on_hover_text("Stop")
                    .clicked()
                {
                    actions.stop = true;
                }
            }

            ui.add_space(12.0);

            // Mute
            let mute_color = if info.muted || info.volume == 0.0 {
                colors.text_muted
            } else {
                colors.text
            };
            if flat_btn(ui, "M", mute_color, 18.0)
                .on_hover_text("Mute (M)")
                .clicked()
            {
                let _ = state.toggle_mute();
            }

            // Volume
            let mut vol = info.volume;
            let vol_slider = ui.add_sized(
                [70.0, 14.0],
                egui::Slider::new(&mut vol, 0.0..=100.0)
                    .trailing_fill(true)
                    .step_by(1.0)
                    .show_value(false),
            );
            if vol_slider.changed() {
                let _ = state.set_volume(vol);
            }

            ui.label(
                RichText::new(format!("{:.0}%", info.volume))
                    .font(FontId::monospace(10.0))
                    .color(colors.text_muted),
            );

            // Filename（右侧）
            if ui.available_width() > 100.0 {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if let Some(name) = &info.filename {
                        let display = std::path::Path::new(name)
                            .file_name()
                            .unwrap_or_default()
                            .to_string_lossy();
                        ui.label(
                            RichText::new(display.to_string())
                                .font(FontId::proportional(11.0))
                                .color(colors.text_muted),
                        );
                    }
                });
            }
        });

        actions
    }
}

fn format_time(secs: f64) -> String {
    if secs.is_nan() || secs < 0.0 {
        return "00:00".into();
    }
    let total = secs as u64;
    let h = total / 3600;
    let m = (total % 3600) / 60;
    let s = total % 60;
    if h > 0 {
        format!("{}:{:02}:{:02}", h, m, s)
    } else {
        format!("{:02}:{:02}", m, s)
    }
}
