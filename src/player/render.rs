use std::ffi::CString;

use glow::HasContext;
use libmpv2::render::*;
use libmpv2::*;

#[cfg(target_os = "windows")]
fn resolve_gl_symbol(name: &str) -> *mut std::ffi::c_void {
    let c_name = CString::new(name).unwrap();

    type WglGetProcAddress = unsafe extern "system" fn(*const i8) -> *mut std::ffi::c_void;
    type GetProcAddress =
        unsafe extern "system" fn(*mut std::ffi::c_void, *const u8) -> *mut std::ffi::c_void;
    type GetModuleHandleA = unsafe extern "system" fn(*const u8) -> *mut std::ffi::c_void;

    let opengl32 = unsafe { libloading::Library::new("opengl32.dll") }.ok();
    if let Some(lib) = &opengl32 {
        if let Ok(f) = unsafe { lib.get::<WglGetProcAddress>(b"wglGetProcAddress\0") } {
            let ptr = unsafe { f(c_name.as_ptr()) };
            if !ptr.is_null() {
                return ptr;
            }
        }
    }

    let kernel32 = unsafe { libloading::Library::new("kernel32.dll") }.ok();
    if let Some(k32) = &kernel32 {
        if let (Ok(get_mod), Ok(get_proc)) = (
            unsafe { k32.get::<GetModuleHandleA>(b"GetModuleHandleA\0") },
            unsafe { k32.get::<GetProcAddress>(b"GetProcAddress\0") },
        ) {
            let h = unsafe { get_mod(b"opengl32.dll\0".as_ptr()) };
            if !h.is_null() {
                let ptr = unsafe { get_proc(h, c_name.as_ptr() as *const u8) };
                if !ptr.is_null() {
                    return ptr;
                }
            }
        }
    }

    eprintln!("GL symbol '{}' not found", name);
    std::ptr::null_mut()
}

#[cfg(not(target_os = "windows"))]
fn resolve_gl_symbol(name: &str) -> *mut std::ffi::c_void {
    let c_name = CString::new(name).unwrap();
    let lib = unsafe { libloading::Library::new("libGL.so.1") }.ok();
    if let Some(lib) = &lib {
        type EglGetProcAddress = unsafe extern "C" fn(*const i8) -> *mut std::ffi::c_void;
        if let Ok(f) = unsafe { lib.get::<EglGetProcAddress>(b"eglGetProcAddress\0") } {
            return unsafe { f(c_name.as_ptr()) };
        }
    }
    std::ptr::null_mut()
}

const VS_SRC: &str = r#"#version 330 core
out vec2 v_uv;
void main() {
    vec2 pos = vec2(
        float((gl_VertexID & 1) << 2) - 1.0,
        float((gl_VertexID & 2) << 1) - 1.0
    );
    gl_Position = vec4(pos, 0.0, 1.0);
    v_uv = pos * 0.5 + 0.5;
}
"#;

const FS_SRC: &str = r#"#version 330 core
in vec2 v_uv;
out vec4 frag_color;
uniform sampler2D u_video;
void main() {
    frag_color = texture(u_video, v_uv);
}
"#;

pub struct VideoRenderer {
    render_ctx: RenderContext,
    gl: std::sync::Arc<glow::Context>,
    fbo: glow::Framebuffer,
    texture: glow::Texture,
    program: glow::Program,
    vao: glow::VertexArray,
    fbo_width: i32,
    fbo_height: i32,
}

impl VideoRenderer {
    pub fn new(
        gl: &std::sync::Arc<glow::Context>,
        mpv_handle: &mut libmpv2_sys::mpv_handle,
    ) -> Result<VideoRenderer> {
        let opengl_params = OpenGLInitParams {
            get_proc_address: |_: &(), name: &str| resolve_gl_symbol(name),
            ctx: (),
        };

        let render_ctx = RenderContext::new(
            mpv_handle,
            [
                RenderParam::ApiType(RenderParamApiType::OpenGl),
                RenderParam::InitParams(opengl_params),
                RenderParam::AdvancedControl(true),
            ],
        )?;

        let gl = gl.clone();
        unsafe {
            let vao = gl.create_vertex_array().unwrap();
            let program = compile_program(&gl, VS_SRC, FS_SRC);
            let (fbo, texture) = create_fbo(&gl, 1920, 1080);

            Ok(VideoRenderer {
                render_ctx,
                gl,
                fbo,
                texture,
                program,
                vao,
                fbo_width: 1920,
                fbo_height: 1080,
            })
        }
    }

    pub fn update(&self) -> Result<MpvRenderUpdate> {
        self.render_ctx.update()
    }

    pub fn render_to_fbo(&self) -> Result<()> {
        let fbo_raw: u32 = unsafe { std::mem::transmute(self.fbo) };
        self.render_ctx
            .render::<()>(fbo_raw as i32, self.fbo_width, self.fbo_height, true)
    }

    pub fn draw_video_quad(&self) {
        unsafe {
            self.gl.use_program(Some(self.program));
            self.gl.bind_vertex_array(Some(self.vao));
            self.gl.active_texture(glow::TEXTURE0);
            self.gl.bind_texture(glow::TEXTURE_2D, Some(self.texture));
            self.gl.uniform_1_i32(
                self.gl.get_uniform_location(self.program, "u_video").as_ref(),
                0,
            );
            self.gl.draw_arrays(glow::TRIANGLES, 0, 3);
            self.gl.bind_texture(glow::TEXTURE_2D, None);
            self.gl.bind_vertex_array(None);
            self.gl.use_program(None);
        }
    }
}

unsafe fn compile_shader(gl: &glow::Context, src: &str, ty: u32) -> glow::Shader {
    let shader = gl.create_shader(ty).unwrap();
    gl.shader_source(shader, src);
    gl.compile_shader(shader);
    if !gl.get_shader_compile_status(shader) {
        panic!("Shader error: {}", gl.get_shader_info_log(shader));
    }
    shader
}

unsafe fn compile_program(gl: &glow::Context, vs: &str, fs: &str) -> glow::Program {
    let vs = compile_shader(gl, vs, glow::VERTEX_SHADER);
    let fs = compile_shader(gl, fs, glow::FRAGMENT_SHADER);
    let program = gl.create_program().unwrap();
    gl.attach_shader(program, vs);
    gl.attach_shader(program, fs);
    gl.link_program(program);
    if !gl.get_program_link_status(program) {
        panic!("Program error: {}", gl.get_program_info_log(program));
    }
    gl.delete_shader(vs);
    gl.delete_shader(fs);
    program
}

fn create_fbo(gl: &glow::Context, width: i32, height: i32) -> (glow::Framebuffer, glow::Texture) {
    unsafe {
        let texture = gl.create_texture().unwrap();
        gl.bind_texture(glow::TEXTURE_2D, Some(texture));
        gl.tex_image_2d(
            glow::TEXTURE_2D,
            0,
            glow::RGB8 as i32,
            width,
            height,
            0,
            glow::RGB,
            glow::UNSIGNED_BYTE,
            glow::PixelUnpackData::Slice(None),
        );
        gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_MIN_FILTER, glow::LINEAR as i32);
        gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_MAG_FILTER, glow::LINEAR as i32);
        gl.bind_texture(glow::TEXTURE_2D, None);

        let fbo = gl.create_framebuffer().unwrap();
        gl.bind_framebuffer(glow::FRAMEBUFFER, Some(fbo));
        gl.framebuffer_texture_2d(
            glow::FRAMEBUFFER,
            glow::COLOR_ATTACHMENT0,
            glow::TEXTURE_2D,
            Some(texture),
            0,
        );
        gl.bind_framebuffer(glow::FRAMEBUFFER, None);
        (fbo, texture)
    }
}
