mod app;
mod player;
mod shortcuts;
mod ui;

use app::VideoPlayerApp;

fn main() {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([960.0, 560.0])
            .with_min_inner_size([480.0, 360.0])
            .with_title("iplayer")
            .with_decorations(false),
        ..Default::default()
    };

    eframe::run_native(
        "iplayer",
        options,
        Box::new(|cc| {
            app::apply_theme(&cc.egui_ctx, app::Theme::Dark);
            let app = VideoPlayerApp::new(cc.gl.as_ref());
            Ok(Box::new(app))
        }),
    )
    .expect("iplayer 启动失败");
}
