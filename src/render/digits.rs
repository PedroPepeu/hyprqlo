use glow::HasContext;

pub struct DigitAtlas {
    pub texture: glow::Texture,
}

impl DigitAtlas {
    pub fn new(gl: &glow::Context) -> Self {
        // We will generate a texture atlas for digits 0-9.
        // Single texture, arranged horizontally.
        // Width: 10 * digit_width
        // Height: digit_height
        // Let's use 64x128 per digit.
        let digit_w = 64;
        let digit_h = 128;
        let total_w = digit_w * 10;
        let total_h = digit_h;
        
        // Data buffer (RGBA)
        let mut data = vec![0u8; (total_w * total_h * 4) as usize];
        
        // 7-segment definitions
        // Segments: A(top), B(top-right), C(bot-right), D(bot), E(bot-left), F(top-left), G(mid)
        // 0: A B C D E F
        // 1: B C
        // 2: A B G E D
        // 3: A B G C D
        // 4: F G B C
        // 5: A F G C D
        // 6: A F E D C G
        // 7: A B C
        // 8: A B C D E F G
        // 9: A B C F G
        
        let segments = [
            0b00111111, // 0 
            0b00000110, // 1
            0b01011011, // 2
            0b01001111, // 3
            0b01100110, // 4
            0b01101101, // 5
            0b01111101, // 6
            0b00000111, // 7
            0b01111111, // 8
            0b01101111, // 9
        ];
        
        for digit in 0..10 {
           let mask = segments[digit];
           let base_x = digit * digit_w;
           
           draw_digit_on_buffer(&mut data, base_x, 0, digit_w, digit_h, total_w, mask);
        }

        let texture = unsafe { gl.create_texture().unwrap() };
        unsafe {
            gl.bind_texture(glow::TEXTURE_2D, Some(texture));
            gl.tex_image_2d(
                glow::TEXTURE_2D,
                0,
                glow::RGBA as i32,
                total_w as i32,
                total_h as i32,
                0,
                glow::RGBA,
                glow::UNSIGNED_BYTE,
                glow::PixelUnpackData::Slice(Some(&data)),
            );
            gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_MIN_FILTER, glow::LINEAR as i32);
            gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_MAG_FILTER, glow::LINEAR as i32);
            gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_WRAP_S, glow::CLAMP_TO_EDGE as i32);
            gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_WRAP_T, glow::CLAMP_TO_EDGE as i32);
        }
        
        Self { texture }
    }
}

fn draw_digit_on_buffer(data: &mut [u8], ox: usize, oy: usize, w: usize, h: usize, stride_w: usize, mask: u8) {
    // Simple blocky segments
    let thickness = 8;
    let margin = 4;
    
    // Helper to fill rect
    let mut fill_rect = |x: usize, y: usize, rw: usize, rh: usize| {
        for iy in y..(y+rh) {
            for ix in x..(x+rw) {
                if ix >= w || iy >= h { continue; }
                let idx = ((oy + iy) * stride_w + (ox + ix)) * 4;
                data[idx] = 255;
                data[idx+1] = 255;
                data[idx+2] = 255;
                data[idx+3] = 255;
            }
        }
    };
    
    // Segments coords
    // A: top horiz
    if mask & 1 != 0 { fill_rect(margin, margin, w - 2*margin, thickness); }
    // B: top right vert
    if mask & 2 != 0 { fill_rect(w - margin - thickness, margin, thickness, h/2 - margin); }
    // C: bot right vert
    if mask & 4 != 0 { fill_rect(w - margin - thickness, h/2, thickness, h/2 - margin); }
    // D: bot horiz
    if mask & 8 != 0 { fill_rect(margin, h - margin - thickness, w - 2*margin, thickness); }
    // E: bot left vert
    if mask & 16 != 0 { fill_rect(margin, h/2, thickness, h/2 - margin); }
    // F: top left vert
    if mask & 32 != 0 { fill_rect(margin, margin, thickness, h/2 - margin); }
    // G: mid horiz
    if mask & 64 != 0 { fill_rect(margin, h/2 - thickness/2, w - 2*margin, thickness); }
}
