use super::{Color, PixelWriter};
use alloc::vec::Vec;

pub struct Window {
    width: u32,
    height: u32,
    buffer: Vec<Color>,
    pub transparent: Option<Color>,
}
impl Window {
    pub fn new(width: u32, height: u32) -> Window {
        Window {
            width,
            height,
            buffer: alloc::vec![Color::BLACK; (width * height) as usize],
            transparent: None,
        }
    }
    pub fn get_pixel(&self, x: u32, y: u32) -> Color {
        self.buffer[(y * self.width + x) as usize]
    }
    pub fn width(&self) -> u32 {
        self.width
    }
    pub fn height(&self) -> u32 {
        self.height
    }
}
impl PixelWriter for Window {
    fn write_pixel(&mut self, x: u32, y: u32, color: Color) {
        self.buffer[(y * self.width + x) as usize] = color;
    }
}
