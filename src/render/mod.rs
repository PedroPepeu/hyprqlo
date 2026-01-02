use glow::HasContext;
mod digits;
use digits::DigitAtlas;
use glutin::{
    config::ConfigTemplateBuilder,
    context::{ContextAttributesBuilder, NotCurrentGlContext},
    display::GetGlDisplay,
    prelude::*,
    surface::{SurfaceAttributesBuilder, WindowSurface, GlSurface},
};
use glutin::api::egl::{
    display::Display,
    surface::Surface,
    context::PossiblyCurrentContext,
};
use raw_window_handle::{
    RawDisplayHandle, RawWindowHandle, WaylandDisplayHandle, WaylandWindowHandle,
};
use std::ffi::CString;
use std::num::NonZeroU32;
use wayland_client::protocol::wl_surface::WlSurface;
use wayland_client::{Proxy, Connection};
use wayland_egl::WlEglSurface;

pub struct GlRenderer {
    pub display: Display,
    pub context: PossiblyCurrentContext,
    pub surface: Surface<WindowSurface>,
    pub gl: glow::Context,
    pub egl_surface: WlEglSurface,
    
    // GL Resources
    // GL Resources
    pub program: glow::Program,
    pub vao: glow::VertexArray,
    pub atlas: DigitAtlas,
}

const VERTEX_SHADER_SOURCE: &str = r#"
#version 330 core
layout (location = 0) in vec2 aPos;
layout (location = 1) in vec2 aTexCoord;

uniform vec2 uOffset;
uniform vec2 uScale;
// Which digit index (0-9) to draw
uniform float uDigitIndex; 

out vec2 vTexCoord;

void main() {
    vec2 pos = aPos * uScale + uOffset;
    gl_Position = vec4(pos, 0.0, 1.0);
    
    // UV calculation:
    // Atlas has 10 digits horizontally.
    // Each digit is 0.1 width.
    // Base aTexCoord is 0..1 per quad.
    // We map 0..1 to (uDigitIndex * 0.1) .. ((uDigitIndex + 1) * 0.1)
    
    float digitWidth = 0.1;
    float u = aTexCoord.x * digitWidth + (uDigitIndex * digitWidth);
    
    vTexCoord = vec2(u, aTexCoord.y);
}
"#;

const FRAGMENT_SHADER_SOURCE: &str = r#"
#version 330 core
in vec2 vTexCoord;
out vec4 FragColor;

uniform sampler2D uTexture;

void main() {
    FragColor = texture(uTexture, vTexCoord);
}
"#;




impl GlRenderer {
    pub fn new(
        wl_surface: &WlSurface,
        conn: &Connection,
        width: u32,
        height: u32,
    ) -> Self {
        // 1. Get RawDisplayHandle
        let display_ptr = conn.backend().display_ptr();
        let raw_display_handle = RawDisplayHandle::Wayland(
            WaylandDisplayHandle::new(std::ptr::NonNull::new(display_ptr as *mut _).unwrap())
        );

        // 2. Create EGL Display
        let gl_display = unsafe { Display::new(raw_display_handle) }.expect("Failed to create EGL display");

        // 3. Create EGL Surface (WlEglSurface) first to get raw_window_handle for context creation
        let egl_surface = WlEglSurface::new(wl_surface.id(), width as i32, height as i32).expect("Failed to create WlEglSurface");
        
        // 4. Get RawWindowHandle
        let window_ptr = egl_surface.ptr() as *mut _;
        let raw_window_handle = RawWindowHandle::Wayland(
            WaylandWindowHandle::new(std::ptr::NonNull::new(window_ptr).unwrap())
        );

        // 5. Choose Config
        let template = ConfigTemplateBuilder::new().with_alpha_size(0).build();
        let config_iter = unsafe { gl_display.find_configs(template) }.unwrap();
        let config = config_iter.reduce(|config, acc| {
            config
        }).expect("No matching EGL config found");

        // 6. Create Context
        let context_attributes = ContextAttributesBuilder::new().build(Some(raw_window_handle));
        let not_current_context = unsafe { gl_display.create_context(&config, &context_attributes).expect("Failed to create context") };

        // 7. Create Glutin Surface
        let surface_attributes = SurfaceAttributesBuilder::<WindowSurface>::new().build(
            raw_window_handle,
            NonZeroU32::new(width).unwrap(),
            NonZeroU32::new(height).unwrap(),
        );
        let surface = unsafe { 
            gl_display.create_window_surface(&config, &surface_attributes).unwrap() 
        };

        // 8. Make Current
        let context = not_current_context.make_current(&surface).unwrap();

        // 9. Glow
        let gl = unsafe { glow::Context::from_loader_function(|s| {
            gl_display.get_proc_address(&CString::new(s).unwrap()) as *const _
        }) };
        
        // 10. Init Resources
        let (program, vao) = unsafe {
            let program = gl.create_program().expect("Cannot create program");
            
            let vs = gl.create_shader(glow::VERTEX_SHADER).expect("Cannot create VS");
            gl.shader_source(vs, VERTEX_SHADER_SOURCE);
            gl.compile_shader(vs);
            if !gl.get_shader_compile_status(vs) {
                panic!("VS compile error: {}", gl.get_shader_info_log(vs));
            }
            gl.attach_shader(program, vs);
            
            let fs = gl.create_shader(glow::FRAGMENT_SHADER).expect("Cannot create FS");
            gl.shader_source(fs, FRAGMENT_SHADER_SOURCE);
            gl.compile_shader(fs);
             if !gl.get_shader_compile_status(fs) {
                panic!("FS compile error: {}", gl.get_shader_info_log(fs));
            }
            gl.attach_shader(program, fs);
            
            gl.link_program(program);
            if !gl.get_program_link_status(program) {
                panic!("Link error: {}", gl.get_program_info_log(program));
            }
            
            // Quad data: Pos(2), Tex(2)
            // Interleaved: x, y, u, v
            let vertices: [f32; 16] = [
                // Top Right
                 0.5,  0.5,  1.0, 0.0,
                // Top Left
                -0.5,  0.5,  0.0, 0.0,
                // Bot Left
                -0.5, -0.5,  0.0, 1.0,
                // Bot Right
                 0.5, -0.5,  1.0, 1.0, 
            ];
            
            let vao = gl.create_vertex_array().expect("Cannot create VAO");
            gl.bind_vertex_array(Some(vao));
            
            let vbo = gl.create_buffer().expect("Cannot create VBO");
            gl.bind_buffer(glow::ARRAY_BUFFER, Some(vbo));
            gl.buffer_data_u8_slice(glow::ARRAY_BUFFER, bytemuck::cast_slice(&vertices), glow::STATIC_DRAW);
            
            // Pos
            gl.enable_vertex_attrib_array(0);
            gl.vertex_attrib_pointer_f32(0, 2, glow::FLOAT, false, 16, 0); 
            
            // Tex
            gl.enable_vertex_attrib_array(1);
            gl.vertex_attrib_pointer_f32(1, 2, glow::FLOAT, false, 16, 8); 
            
            (program, vao)
        };
        
        let atlas = DigitAtlas::new(&gl);

        Self {
            display: gl_display,
            context,
            surface,
            gl,
            egl_surface,
            program,
            vao,
            atlas,
        }
    }

    pub fn resize(&mut self, width: u32, height: u32) {
        self.egl_surface.resize(width as i32, height as i32, 0, 0);
        self.surface.resize(
            &self.context,
            NonZeroU32::new(width).unwrap(),
            NonZeroU32::new(height).unwrap(),
        );
        unsafe {
            self.gl.viewport(0, 0, width as i32, height as i32);
        }
    }

    pub fn draw(&self) {
        unsafe {
            self.context.make_current(&self.surface).unwrap();
            
            self.gl.clear_color(0.1, 0.1, 0.1, 1.0);
            self.gl.clear(glow::COLOR_BUFFER_BIT);
            
            self.gl.use_program(Some(self.program));
            self.gl.bind_vertex_array(Some(self.vao));
            
            // Get Uniforms
            let u_offset = self.gl.get_uniform_location(self.program, "uOffset");
            let u_scale = self.gl.get_uniform_location(self.program, "uScale");
            
            // Draw 4 boxes
            // Scale: 0.2 width, 0.4 height.
            self.gl.uniform_2_f32(u_scale.as_ref(), 0.3, 0.6);
            
            // Positions: -0.45, -0.15, 0.15, 0.45
            let x_positions = [-0.48, -0.16, 0.16, 0.48];
            
            self.gl.use_program(Some(self.program));
            self.gl.bind_vertex_array(Some(self.vao));
            
            // Bind Texture
            self.gl.active_texture(glow::TEXTURE0);
            self.gl.bind_texture(glow::TEXTURE_2D, Some(self.atlas.texture));
            
            // Get Uniforms
            let u_offset = self.gl.get_uniform_location(self.program, "uOffset");
            let u_scale = self.gl.get_uniform_location(self.program, "uScale");
            let u_digit = self.gl.get_uniform_location(self.program, "uDigitIndex");
            let u_texture = self.gl.get_uniform_location(self.program, "uTexture");
            
            self.gl.uniform_1_i32(u_texture.as_ref(), 0);
            self.gl.uniform_2_f32(u_scale.as_ref(), 0.3, 0.6);
            
            // Update time
            let now = chrono::Local::now();
            let h = now.format("%H").to_string();
            let m = now.format("%M").to_string();
            let digits = [
                h.chars().nth(0).unwrap().to_digit(10).unwrap() as f32,
                h.chars().nth(1).unwrap().to_digit(10).unwrap() as f32,
                m.chars().nth(0).unwrap().to_digit(10).unwrap() as f32,
                m.chars().nth(1).unwrap().to_digit(10).unwrap() as f32,
            ];
            
            // Positions: -0.48, -0.16, 0.16, 0.48
            let x_positions = [-0.48, -0.16, 0.16, 0.48];
            
            for (i, x) in x_positions.iter().enumerate() {
                 self.gl.uniform_2_f32(u_offset.as_ref(), *x, 0.0);
                 self.gl.uniform_1_f32(u_digit.as_ref(), digits[i]);
                 // Draw 4 vertices. Mode is TRIANGLE_FAN (0,1,2,3)
                 self.gl.draw_arrays(glow::TRIANGLE_FAN, 0, 4);
            }
            
            self.surface.swap_buffers(&self.context).unwrap();
        }
    }
}
