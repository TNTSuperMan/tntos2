use super::PixelWriter;
use crate::utils::once::Once;

pub static OPTIONS: Once<Options> = Once::new();
pub struct Options {
    options: shared::FrameBufferOptions,
}
impl core::ops::Deref for Options {
    type Target = shared::FrameBufferOptions;
    fn deref(&self) -> &Self::Target {
        &self.options
    }
}
// SAFETY: うんこ
unsafe impl Sync for Options {}
unsafe impl Send for Options {}

pub fn init_screen(options: shared::FrameBufferOptions) {
    Once::init(&OPTIONS, Options { options });
    ScreenWriter.write_rect(
        0,
        0,
        OPTIONS.horizontal_resolution,
        OPTIONS.vertical_resolution,
        super::Color::WHITE,
    );
}

pub struct ScreenWriter;
impl PixelWriter for ScreenWriter {
    fn write_pixel(&mut self, x: u32, y: u32, color: super::Color) {
        // FIXME: パフォーマンスがうんこなので助けてください plz impl PixelWriter::write_rect
        if x >= OPTIONS.horizontal_resolution || y >= OPTIONS.vertical_resolution {
            return;
        }
        let ptr: *mut u8 = unsafe {
            OPTIONS
                .frame_buffer
                .byte_add(((OPTIONS.pixels_per_scanline * y + x) * 4) as usize)
                .cast()
        };
        for (i, c) in color.to_arr(&OPTIONS.pixel_format).into_iter().enumerate() {
            unsafe { ptr.byte_add(i).write_volatile(c) }
        }
    }
}
