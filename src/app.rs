//! iplayer — macOS 设计语言：交通灯按钮、柔和配色、精致控件

use std::collections::VecDeque;
use std::sync::Arc;

use glow::Context as GlContext;
use egui::{
    Align2, Color32, FontId, Id, Margin, RichText, Sense, Stroke, Vec2, ViewportCommand,
};

use crate::player::render::VideoRenderer;
use crate::player::state::PlayerState;
use crate::shortcuts;
use crate::ui::controls::{ControlsWidget, PlaybackInfo};
use crate::ui::file_dialog;
use crate::ui::video_widget::VideoWidget;

// ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
// Theme — macOS 配色
// ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━

#[derive(Clone, Copy, PartialEq)]
pub enum Theme {
    Dark,
    Light,
}

pub struct ThemeColors {
    pub panel_fill: Color32,
    pub window_fill: Color32,
    pub text: Color32,
    pub text_muted: Color32,
    pub accent: Color32,
    pub control_bg: Color32,
    pub control_hover: Color32,
    pub control_active: Color32,
    pub selection: Color32,
    // macOS 交通灯
    pub btn_close: Color32,
    pub btn_minimize: Color32,
    pub btn_maximize: Color32,
}

impl Theme {
    pub fn colors(&self) -> ThemeColors {
        match self {
            Theme::Dark => ThemeColors {
                panel_fill: Color32::from_rgb(30, 30, 30),
                window_fill: Color32::from_rgb(40, 40, 40),
                text: Color32::from_rgb(200, 200, 200),
                text_muted: Color32::from_rgb(130, 130, 130),
                accent: Color32::from_rgb(0, 122, 255),
                control_bg: Color32::from_rgb(50, 50, 50),
                control_hover: Color32::from_rgb(65, 65, 65),
                control_active: Color32::from_rgb(75, 75, 75),
                selection: Color32::from_rgb(0, 122, 255),
                btn_close: Color32::from_rgb(255, 95, 87),
                btn_minimize: Color32::from_rgb(255, 189, 46),
                btn_maximize: Color32::from_rgb(39, 201, 63),
            },
            Theme::Light => ThemeColors {
                panel_fill: Color32::from_rgb(246, 246, 246),
                window_fill: Color32::from_rgb(255, 255, 255),
                text: Color32::from_rgb(30, 30, 30),
                text_muted: Color32::from_rgb(120, 120, 120),
                accent: Color32::from_rgb(0, 122, 255),
                control_bg: Color32::from_rgb(230, 230, 230),
                control_hover: Color32::from_rgb(220, 220, 220),
                control_active: Color32::from_rgb(210, 210, 210),
                selection: Color32::from_rgb(0, 122, 255),
                btn_close: Color32::from_rgb(255, 95, 87),
                btn_minimize: Color32::from_rgb(255, 189, 46),
                btn_maximize: Color32::from_rgb(39, 201, 63),
            },
        }
    }
}

pub fn apply_theme(ctx: &egui::Context, theme: Theme) {
    let mut style = (*ctx.global_style()).clone();
    let colors = theme.colors();

    match theme {
        Theme::Dark => style.visuals = egui::Visuals::dark(),
        Theme::Light => style.visuals = egui::Visuals::light(),
    }

    style.visuals.panel_fill = colors.panel_fill;
    style.visuals.window_fill = colors.window_fill;
    style.visuals.extreme_bg_color = colors.control_bg;
    style.visuals.faint_bg_color = colors.control_bg;
    style.visuals.selection.bg_fill = colors.selection;
    style.visuals.widgets.noninteractive.bg_fill = colors.control_bg;
    style.visuals.widgets.noninteractive.fg_stroke.color = colors.text;
    style.visuals.widgets.inactive.bg_fill = colors.control_bg;
    style.visuals.widgets.inactive.fg_stroke.color = colors.text;
    style.visuals.widgets.hovered.bg_fill = colors.control_hover;
    style.visuals.widgets.hovered.fg_stroke.color = colors.text;
    style.visuals.widgets.active.bg_fill = colors.control_active;
    style.visuals.widgets.active.fg_stroke.color = colors.text;

    ctx.set_global_style(style);
}

// ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
// macOS 交通灯按钮
// ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━

/// macOS 风格交通灯（关闭 / 最小化 / 最大化）
fn traffic_light(
    ui: &mut egui::Ui,
    color: Color32,
    icon: &str,
    icon_color: Color32,
) -> egui::Response {
    let size = Vec2::new(12.0, 12.0);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());

    if ui.is_rect_visible(rect) {
        let center = rect.center();
        let radius = 6.0;

        ui.painter()
            .circle_filled(center, radius, color);

        // hover 时显示图标
        if response.hovered() {
            ui.painter().text(
                center,
                Align2::CENTER_CENTER,
                icon,
                FontId::proportional(8.0),
                icon_color,
            );
        }
    }

    response
}

/// 主题切换按钮（圆形，画太阳/月亮图标）
fn theme_toggle_button(ui: &mut egui::Ui, is_dark: bool, colors: &ThemeColors) -> egui::Response {
    let size = Vec2::new(20.0, 20.0);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());

    if ui.is_rect_visible(rect) {
        let center = rect.center();
        let r = 6.0;
        let stroke_color = if response.hovered() {
            colors.text
        } else {
            colors.text_muted
        };
        let stroke = Stroke::new(1.2_f32, stroke_color);

        if is_dark {
            // 月亮：实心圆 + 缺口遮挡
            ui.painter()
                .circle_filled(center, r, stroke_color);
            ui.painter().circle_filled(
                center + Vec2::new(3.0, -2.0),
                r - 1.0,
                colors.panel_fill,
            );
        } else {
            // 太阳：中心圆 + 光线
            ui.painter().circle_stroke(center, r * 0.5, stroke);
            for i in 0..8 {
                let angle = i as f32 * std::f32::consts::FRAC_PI_4;
                let dir = Vec2::new(angle.cos(), angle.sin());
                let start = center + dir * (r * 0.5 + 2.0);
                let end = center + dir * (r - 1.0);
                ui.painter()
                    .line_segment([start, end], stroke);
            }
        }
    }

    response
}

fn now() -> f64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs_f64()
}

// ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
// App
// ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━

pub struct VideoPlayerApp {
    state: PlayerState,
    renderer: Option<VideoRenderer>,
    renderer_init_attempted: bool,
    gl: Option<Arc<GlContext>>,
    pending_files: VecDeque<String>,
    pending_subtitles: VecDeque<String>,
    status_msg: Option<String>,
    toast_deadline: f64,

    is_maximized: bool,
    pub theme: Theme,

    controls_alpha: f32,
    controls_visible: bool,
    last_mouse_move: f64,
}

impl VideoPlayerApp {
    pub fn new(gl: Option<&Arc<GlContext>>) -> Self {
        let state = match PlayerState::new() {
            Ok(s) => s,
            Err(e) => {
                let msg = format!("初始化 mpv 失败: {:?}\n请确认 libmpv-2.dll 存在", e);
                rfd::MessageDialog::new()
                    .set_title("错误")
                    .set_description(&msg)
                    .set_level(rfd::MessageLevel::Error)
                    .show();
                panic!("{}", msg);
            }
        };

        Self {
            state,
            renderer: None,
            renderer_init_attempted: false,
            gl: gl.cloned(),
            pending_files: VecDeque::new(),
            pending_subtitles: VecDeque::new(),
            status_msg: None,
            toast_deadline: 0.0,
            is_maximized: false,
            theme: Theme::Dark,
            controls_alpha: 1.0,
            controls_visible: true,
            last_mouse_move: now(),
        }
    }

    // ── 初始化 & 文件 ──

    fn try_init_renderer(&mut self) {
        if self.renderer_init_attempted {
            return;
        }
        self.renderer_init_attempted = true;

        if let Some(ref gl) = self.gl {
            match VideoRenderer::new(gl, self.state.raw_handle()) {
                Ok(r) => self.renderer = Some(r),
                Err(e) => {
                    eprintln!("渲染初始化失败: {:?}，回退到 gpu 模式", e);
                    let _ = self.state.set_vo_gpu();
                }
            }
        }
    }

    /// 查找同目录同名字幕文件（.srt / .ass 优先）
    fn find_same_name_subtitle(video_path: &str) -> Option<String> {
        let path = std::path::Path::new(video_path);
        let dir = path.parent()?;
        let stem = path.file_stem()?;
        let subtitle_exts = ["srt", "ass", "ssa", "vtt", "sub"];
        for ext in &subtitle_exts {
            let sub_path = dir.join(format!("{}.{}", stem.to_string_lossy(), ext));
            if sub_path.is_file() {
                return Some(sub_path.to_string_lossy().to_string());
            }
        }
        None
    }

    fn load_pending_file(&mut self) {
        // 处理所有待加载的视频文件（支持多文件拖拽）
        while let Some(path) = self.pending_files.pop_front() {
            match self.state.load_file(&path) {
                Ok(()) => {
                    let name = std::path::Path::new(&path)
                        .file_name()
                        .unwrap_or_default()
                        .to_string_lossy();
                    self.status_msg = Some(format!("已加载: {}", name));

                    // 自动加载同目录同名字幕（AGENTS.md 验收标准）
                    if let Some(sub_path) = Self::find_same_name_subtitle(&path) {
                        let _ = self.state.add_subtitle(&sub_path);
                    }
                    break; // 只加载第一个视频，其余丢弃
                }
                Err(e) => {
                    self.status_msg = Some(format!("错误: {:?}", e));
                }
            }
        }
        // 处理所有待加载的字幕文件
        while let Some(path) = self.pending_subtitles.pop_front() {
            let _ = self.state.add_subtitle(&path);
        }
    }

    fn handle_dropped_files(&mut self, ctx: &egui::Context) {
        let dropped = file_dialog::extract_dropped_files(ctx);
        for (path, is_subtitle) in dropped {
            if is_subtitle {
                self.pending_subtitles.push_back(path);
            } else {
                self.pending_files.push_back(path);
            }
        }
    }

    fn read_playback_info(&self) -> PlaybackInfo {
        PlaybackInfo {
            is_paused: self.state.is_paused().unwrap_or(true),
            is_eof: self.state.is_eof(),
            position: self.state.get_time_pos().unwrap_or(0.0),
            duration: self.state.get_duration().unwrap_or(0.0),
            volume: self.state.get_volume().unwrap_or(80.0),
            muted: self.state.is_muted().unwrap_or(false),
            has_video: self.state.filename.is_some(),
            filename: self.state.filename.clone(),
        }
    }

    fn handle_open_file(&mut self, ctx: &egui::Context) {
        if let Some(path) = file_dialog::open_file_dialog() {
            self.pending_files.push_back(path);
        }
        // 对话框关闭后恢复焦点（避免 mpv 抢走键盘焦点）
        ctx.send_viewport_cmd(ViewportCommand::Focus);
    }

    // ── 控件可见性 & 动画 ──

    fn update_controls_visibility(&mut self, ctx: &egui::Context) {
        let pointer_pos = ctx.input(|i| i.pointer.hover_pos());
        let current_time = now();
        let has_video = self.state.filename.is_some();
        let is_paused = self.state.is_paused().unwrap_or(true);
        let is_eof = self.state.is_eof();

        if let Some(pos) = pointer_pos {
            let screen_h = ctx.content_rect().height();
            let near_bottom = pos.y > screen_h - 100.0;
            let near_top = pos.y < 36.0;

            if near_bottom || near_top || !has_video {
                self.controls_visible = true;
                self.last_mouse_move = current_time;
            } else if ctx.input(|i| i.pointer.is_moving()) {
                self.last_mouse_move = current_time;
                self.controls_visible = true;
            }
        }

        if is_paused || is_eof {
            self.controls_visible = true;
        } else if current_time - self.last_mouse_move > 3.0 {
            self.controls_visible = false;
        }
    }

    fn update_animation(&mut self, ctx: &egui::Context) {
        let has_video = self.state.filename.is_some();
        let is_paused = self.state.is_paused().unwrap_or(true);
        let is_eof = self.state.is_eof();

        let target = if self.controls_visible || !has_video || is_paused || is_eof {
            1.0
        } else {
            0.0
        };

        let dt = ctx.input(|i| i.unstable_dt).min(0.1);
        let speed = 8.0;
        let old = self.controls_alpha;
        self.controls_alpha += (target - self.controls_alpha) * (speed * dt).min(1.0);

        if (self.controls_alpha - old).abs() > 0.001
            || (self.controls_alpha - target).abs() > 0.001
        {
            ctx.request_repaint();
        }
    }

    // ── UI ──

    /// macOS 标题栏：交通灯 + 标题 + 主题切换
    fn show_titlebar(&mut self, ctx: &egui::Context) {
        let colors = self.theme.colors();
        let alpha = self.controls_alpha;

        if alpha < 0.01 {
            return;
        }

        let overlay_alpha = (alpha * 200.0) as u8;
        let bg = Color32::from_rgba_premultiplied(
            colors.panel_fill.r(),
            colors.panel_fill.g(),
            colors.panel_fill.b(),
            overlay_alpha,
        );

        egui::Area::new(Id::new("titlebar_overlay"))
            .anchor(egui::Align2::LEFT_TOP, [0.0, 0.0])
            .order(egui::Order::Foreground)
            .show(ctx, |ui| {
                let screen_w = ctx.content_rect().width();
                ui.set_min_width(screen_w);

                egui::Frame::NONE
                    .fill(bg)
                    .inner_margin(Margin::symmetric(14, 7))
                    .show(ui, |ui| {
                        ui.set_min_width(screen_w - 28.0);
                        ui.horizontal(|ui| {
                            // ── 交通灯 ──
                            let icon_dark = Color32::from_rgb(80, 0, 0);
                            if traffic_light(ui, colors.btn_close, "x", icon_dark).clicked() {
                                ctx.send_viewport_cmd(ViewportCommand::Close);
                            }
                            ui.add_space(8.0);
                            if traffic_light(ui, colors.btn_minimize, "-", icon_dark).clicked() {
                                ctx.send_viewport_cmd(ViewportCommand::Minimized(true));
                            }
                            ui.add_space(8.0);
                            if traffic_light(ui, colors.btn_maximize, "+", icon_dark).clicked() {
                                self.is_maximized = !self.is_maximized;
                                ctx.send_viewport_cmd(ViewportCommand::Maximized(
                                    self.is_maximized,
                                ));
                            }

                            ui.add_space(16.0);

                            // ── 标题 ──
                            ui.label(
                                RichText::new("iplayer")
                                    .size(13.0)
                                    .color(colors.text_muted),
                            );

                            // ── 可拖拽区域 ──
                            let right_btn_w = 28.0;
                            let available =
                                (ui.available_width() - right_btn_w).max(0.0);
                            let (_, drag) = ui.allocate_exact_size(
                                Vec2::new(available, 20.0),
                                Sense::click_and_drag(),
                            );
                            if drag.drag_started() {
                                ctx.send_viewport_cmd(ViewportCommand::StartDrag);
                            }
                            if drag.double_clicked() {
                                self.is_maximized = !self.is_maximized;
                                ctx.send_viewport_cmd(ViewportCommand::Maximized(
                                    self.is_maximized,
                                ));
                            }

                            // ── 主题切换 ──
                            if theme_toggle_button(ui, self.theme == Theme::Dark, &colors)
                                .clicked()
                            {
                                self.theme = match self.theme {
                                    Theme::Dark => Theme::Light,
                                    Theme::Light => Theme::Dark,
                                };
                                apply_theme(ctx, self.theme);
                            }
                        });
                    });
            });
    }

    /// 播放结束提示
    fn show_eof_overlay(&self, ctx: &egui::Context) {
        let colors = self.theme.colors();
        let muted = Color32::from_rgba_premultiplied(
            colors.text_muted.r(),
            colors.text_muted.g(),
            colors.text_muted.b(),
            180,
        );

        egui::Area::new(Id::new("eof_overlay"))
            .anchor(egui::Align2::CENTER_CENTER, [0.0, -20.0])
            .interactable(false)
            .show(ctx, |ui| {
                ui.vertical_centered(|ui| {
                    ui.label(RichText::new("播放结束").size(24.0).color(muted));
                    ui.add_space(8.0);
                    ui.label(
                        RichText::new("按空格键重播，或打开新文件")
                            .size(12.0)
                            .color(Color32::from_rgba_premultiplied(
                                colors.text_muted.r(),
                                colors.text_muted.g(),
                                colors.text_muted.b(),
                                100,
                            )),
                    );
                });
            });
    }

    /// Toast 通知（状态消息显示 3 秒后自动消失）
    fn update_toast(&mut self) {
        if self.status_msg.is_some() {
            if self.toast_deadline == 0.0 {
                self.toast_deadline = now() + 3.0;
            }
            if now() > self.toast_deadline {
                self.status_msg = None;
                self.toast_deadline = 0.0;
            }
        } else {
            self.toast_deadline = 0.0;
        }
    }

    fn show_toast(&self, ctx: &egui::Context) {
        if let Some(ref msg) = self.status_msg {
            let is_error = msg.starts_with("错误");
            let bg_color = if is_error {
                Color32::from_rgba_premultiplied(180, 40, 40, 220)
            } else {
                Color32::from_rgba_premultiplied(40, 120, 40, 220)
            };

            egui::Area::new(Id::new("toast"))
                .anchor(egui::Align2::CENTER_TOP, [0.0, 50.0])
                .order(egui::Order::Foreground)
                .show(ctx, |ui| {
                    egui::Frame::NONE
                        .fill(bg_color)
                        .corner_radius(egui::CornerRadius::same(6))
                        .inner_margin(Margin::symmetric(16, 8))
                        .show(ui, |ui| {
                            ui.label(
                                RichText::new(msg.as_str())
                                    .font(FontId::proportional(13.0))
                                    .color(Color32::WHITE),
                            );
                        });
                });
        }
    }

    /// 空状态
    fn show_empty_state(&self, ctx: &egui::Context) {
        let colors = self.theme.colors();
        let muted = Color32::from_rgba_premultiplied(
            colors.text_muted.r(),
            colors.text_muted.g(),
            colors.text_muted.b(),
            60,
        );

        egui::Area::new(Id::new("empty_state"))
            .anchor(egui::Align2::CENTER_CENTER, [0.0, -40.0])
            .interactable(false)
            .show(ctx, |ui| {
                ui.vertical_centered(|ui| {
                    ui.label(RichText::new("iplayer").size(32.0).color(muted));
                    ui.add_space(16.0);
                    ui.label(
                        RichText::new("拖拽视频文件到窗口，或按 O 打开")
                            .size(14.0)
                            .color(colors.text_muted),
                    );
                    ui.add_space(20.0);

                    // 快捷键提示
                    let hint_color = Color32::from_rgba_premultiplied(
                        colors.text_muted.r(),
                        colors.text_muted.g(),
                        colors.text_muted.b(),
                        120,
                    );
                    let shortcuts = [
                        ("Space", "播放 / 暂停"),
                        ("←  →", "快退 / 快进 5s"),
                        ("↑  ↓", "音量 +/-"),
                        ("M", "静音"),
                        ("F", "全屏"),
                        ("O", "打开文件"),
                    ];
                    for (key, desc) in &shortcuts {
                        ui.horizontal(|ui| {
                            ui.add_space(80.0);
                            ui.label(
                                RichText::new(*key)
                                    .font(FontId::monospace(11.0))
                                    .color(colors.text_muted),
                            );
                            ui.add_space(12.0);
                            ui.label(
                                RichText::new(*desc)
                                    .font(FontId::proportional(11.0))
                                    .color(hint_color),
                            );
                        });
                    }
                });
            });
    }
}

// ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
// eframe::App
// ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━

impl eframe::App for VideoPlayerApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();

        self.try_init_renderer();
        self.handle_dropped_files(&ctx);
        self.load_pending_file();
        self.update_toast();
        self.update_controls_visibility(&ctx);
        self.update_animation(&ctx);

        let info = self.read_playback_info();

        // 有视频时持续刷新（播放中 / EOF 刚到达需要更新 UI）
        if info.has_video {
            ctx.request_repaint();
        }

        // 1. 视频
        let video_response = egui::CentralPanel::default()
            .frame(egui::Frame::NONE)
            .show_inside(ui, |ui| {
                if let Some(ref renderer) = self.renderer {
                    VideoWidget::show(ui, renderer)
                } else {
                    VideoWidget::show_placeholder(ui)
                }
            })
            .inner;

        // 双击视频区域切换全屏（AGENTS.md 验收标准）
        if video_response.double_clicked() {
            self.is_maximized = !self.is_maximized;
            ctx.send_viewport_cmd(ViewportCommand::Maximized(self.is_maximized));
        }

        // 2. 空状态
        if !info.has_video {
            self.show_empty_state(&ctx);
        }

        // 2b. 播放结束提示
        if info.has_video && info.is_eof {
            self.show_eof_overlay(&ctx);
        }

        // 3. 标题栏
        self.show_titlebar(&ctx);

        // 4. 底部控件（全宽，参考 Win11 电影播放器）
        if self.controls_alpha > 0.01 {
            let colors = self.theme.colors();
            let overlay_alpha = (self.controls_alpha * 220.0) as u8;
            let bg = Color32::from_rgba_premultiplied(
                colors.panel_fill.r(),
                colors.panel_fill.g(),
                colors.panel_fill.b(),
                overlay_alpha,
            );

            egui::Area::new(Id::new("controls_overlay"))
                .anchor(egui::Align2::LEFT_BOTTOM, [0.0, 0.0])
                .order(egui::Order::Foreground)
                .show(&ctx, |ui| {
                    let screen_w = ctx.content_rect().width();
                    ui.set_min_width(screen_w);
                    egui::Frame::NONE
                        .fill(bg)
                        .inner_margin(Margin::symmetric(16, 10))
                        .show(ui, |ui| {
                            ui.set_min_width(screen_w - 32.0);
                            let actions =
                                ControlsWidget::show(ui, &self.state, &info, &colors);
                            if actions.open_file {
                                self.handle_open_file(&ctx);
                            }
                            if actions.stop {
                                let _ = self.state.stop_playback();
                            }
                            if actions.replay {
                                let _ = self.state.replay();
                            }
                        });
                });
        }

        // 5. 快捷键
        let shortcut_action = shortcuts::handle_shortcuts(&ctx, &self.state);
        match shortcut_action {
            shortcuts::ShortcutAction::OpenFile => self.handle_open_file(&ctx),
            shortcuts::ShortcutAction::ToggleFullscreen => {
                self.is_maximized = !self.is_maximized;
                ctx.send_viewport_cmd(ViewportCommand::Maximized(self.is_maximized));
            }
            shortcuts::ShortcutAction::ExitFullscreen => {
                if self.is_maximized {
                    self.is_maximized = false;
                    ctx.send_viewport_cmd(ViewportCommand::Maximized(false));
                }
            }
            shortcuts::ShortcutAction::None => {}
        }

        // 6. Toast 通知
        self.show_toast(&ctx);
    }
}
