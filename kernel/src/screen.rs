use crate::utils::once::Once;
use core::fmt;

#[derive(Clone, Copy)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}
#[allow(unused)]
impl Color {
    pub const WHITE: Color = Color::from_rgb(255, 255, 255);
    pub const BLACK: Color = Color::from_rgb(0, 0, 0);
    pub const RED: Color = Color::from_rgb(255, 0, 0);
    pub const GREEN: Color = Color::from_rgb(0, 255, 0);
    pub const BLUE: Color = Color::from_rgb(0, 0, 255);
    pub const fn from_rgb(r: u8, g: u8, b: u8) -> Color {
        Color { r, g, b }
    }
    pub fn to_arr(self, format: &shared::PixelFormat) -> [u8; 4] {
        match format {
            shared::PixelFormat::Rgb => [self.r, self.g, self.b, 0],
            shared::PixelFormat::Bgr => [self.b, self.g, self.r, 0],
        }
    }
}

pub static SCREEN: Once<Screen> = Once::new();

static FONT: &[u8; 16 * 128] = include_bytes!("../../font.bin");

pub unsafe fn assume_init_screen(options: shared::FrameBufferOptions) {
    let screen = unsafe { Screen::from_options(options) };
    Once::init(&SCREEN, screen);
}

pub struct Screen {
    pub buffer: *mut u8,
    pub width: u32,
    pub height: u32,
    pub pixels_per_scanline: u32,
    pub pixel_format: shared::PixelFormat,
}
// どうせマルチコアで動かさないしGOPのバッファは雑に扱ってもええでしょ(は？)
unsafe impl Send for Screen {}
unsafe impl Sync for Screen {}
impl Screen {
    pub unsafe fn from_options(options: shared::FrameBufferOptions) -> Self {
        Self {
            buffer: options.frame_buffer,
            width: options.horizontal_resolution,
            height: options.vertical_resolution,
            pixels_per_scanline: options.pixels_per_scanline,
            pixel_format: options.pixel_format,
        }
    }
    pub fn write_pixel(&self, x: u32, y: u32, color: Color) {
        if x >= self.width {
            return;
        }
        if y >= self.height {
            return;
        }
        let index = ((self.pixels_per_scanline * y + x) * 4) as usize;
        let color = color.to_arr(&self.pixel_format);

        // SAFETY: pixels_per_scanline * vertical_resolution * 4 <= frame_buffer_length はローダーが保証する
        // 先程xとyが範囲内にあることを確認したため安全だと思われる
        let b = unsafe { self.buffer.add(index) };
        for (i, c) in color.into_iter().enumerate() {
            unsafe {
                b.add(i).write_volatile(c);
            }
        }
    }
    pub fn write_rect(&self, x: u32, y: u32, width: u32, height: u32, color: Color) {
        for xi in x..(x + width) {
            for yi in y..(y + height) {
                self.write_pixel(xi, yi, color);
            }
        }
    }
    pub fn write_ascii(&self, x: u32, y: u32, color: Color, c: char) {
        if c.is_ascii() {
            let idx = (c as usize) * 16;
            for (yi, line) in FONT[idx..(idx + 16)].iter().enumerate() {
                for xi in 0..8 {
                    if *line & (0b10000000 >> xi) != 0 {
                        self.write_pixel(x + xi, y + (yi as u32), color);
                    }
                }
            }
        }
    }
    pub fn write_fmt(&self, x: u32, y: u32, color: Color, args: fmt::Arguments<'_>) {
        fmt::write(&mut self.str_writer(x, y, color), args).unwrap();
    }
    pub fn str_writer(&self, x: u32, y: u32, color: Color) -> ScrWriter<'_> {
        ScrWriter {
            screen: self,
            x,
            xi: x,
            yi: y,
            color,
        }
    }
}

pub struct ScrWriter<'a> {
    screen: &'a Screen,
    x: u32,
    xi: u32,
    yi: u32,
    color: Color,
}
impl<'a> fmt::Write for ScrWriter<'a> {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        for c in s.chars() {
            self.screen.write_ascii(self.xi, self.yi, self.color, c);
            if c == '\n' {
                self.xi = self.x;
                self.yi += 16;
            } else {
                self.xi += 8;
            }
        }
        Ok(())
    }
}
