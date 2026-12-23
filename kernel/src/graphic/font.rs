use super::{Color, PixelWriter};
use core::fmt;

static FONT: &[u8; 16 * 128] = include_bytes!("../../../font.bin");

pub fn write_ascii<W: PixelWriter + ?Sized>(writer: &mut W, x: u32, y: u32, color: Color, c: u8) {
    let c = if c.is_ascii() { c } else { b'?' };
    let idx = (c as usize) * 16;
    for (yi, &line) in FONT[idx..(idx + 16)].iter().enumerate() {
        for xi in 0..8 {
            if line & (0b10000000 >> xi) != 0 {
                writer.write_pixel(x + xi, y + yi as u32, color);
            }
        }
    }
}

pub struct TextWriter<'w, W: PixelWriter + ?Sized> {
    writer: &'w mut W,
    original_x: u32,
    x: u32,
    y: u32,
    color: Color,
}
impl<'w, W: PixelWriter + ?Sized> TextWriter<'w, W> {
    pub fn new(writer: &'w mut W, x: u32, y: u32, color: Color) -> Self {
        TextWriter {
            writer,
            original_x: x,
            x,
            y,
            color,
        }
    }
}
impl<W: PixelWriter + ?Sized> fmt::Write for TextWriter<'_, W> {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        for c in s.chars() {
            write_ascii(
                self.writer,
                self.x,
                self.y,
                self.color,
                if c.is_ascii() { c as u8 } else { b'?' },
            );
            self.x += 8;
            if c == '\n' {
                self.x = self.original_x;
                self.y += 16;
            }
        }
        Ok(())
    }
}
