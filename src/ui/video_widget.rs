use egui::{Sense, Shape};
use glow::HasContext;
use std::sync::Arc;

use crate::player::render::VideoRenderer;

pub struct VideoWidget;

impl VideoWidget {
    pub fn show(ui: &mut egui::Ui, renderer: &VideoRenderer) -> egui::Response {
        let desired = ui.available_size();
        let (rect, response) = ui.allocate_exact_size(desired, Sense::click());

        let pixels_per_point = ui.ctx().pixels_per_point();
        let screen_h_pts = ui.ctx().content_rect().height();

        let render_ctx_ptr = renderer as *const VideoRenderer as usize;

        let r_min_x = rect.min.x;
        let r_min_y = rect.min.y;
        let r_max_x = rect.max.x;
        let r_max_y = rect.max.y;

        let callback = egui::PaintCallback {
            rect,
            callback: Arc::new(egui_glow::CallbackFn::new(
                move |_info: egui::PaintCallbackInfo, painter: &egui_glow::Painter| {
                    let renderer = unsafe { &*(render_ctx_ptr as *const VideoRenderer) };
                    let _ = renderer.update();
                    let _ = renderer.render_to_fbo();

                    let gl = painter.gl();
                    let gl_x = (r_min_x * pixels_per_point) as i32;
                    let gl_y = ((screen_h_pts - r_max_y) * pixels_per_point) as i32;
                    let gl_w = ((r_max_x - r_min_x) * pixels_per_point) as i32;
                    let gl_h = ((r_max_y - r_min_y) * pixels_per_point) as i32;

                    unsafe {
                        gl.viewport(gl_x, gl_y, gl_w, gl_h);
                        gl.enable(glow::SCISSOR_TEST);
                        gl.scissor(gl_x, gl_y, gl_w, gl_h);
                        renderer.draw_video_quad();
                        gl.disable(glow::SCISSOR_TEST);
                    }
                },
            )),
        };
        ui.painter().add(Shape::Callback(callback));
        response
    }

    pub fn show_placeholder(ui: &mut egui::Ui) -> egui::Response {
        let available = ui.available_size();
        let (rect, response) = ui.allocate_exact_size(available, Sense::click());

        ui.painter().rect_filled(rect, 0.0, egui::Color32::from_rgb(15, 17, 21));
        response
    }
}
