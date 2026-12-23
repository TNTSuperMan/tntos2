pub trait PixelWriter {
    fn write_pixel(&mut self, x: u32, y: u32, color: super::Color);
    fn write_rect(&mut self, x: u32, y: u32, width: u32, height: u32, color: super::Color) {
        for xi in x..(x + width) {
            for yi in y..(y + height) {
                self.write_pixel(xi, yi, color);
            }
        }
    }

    fn write_str(&mut self, x: u32, y: u32, color: super::Color, text: &str) {
        // TextWriteのwrite_strはエラー返さないよね
        core::fmt::Write::write_str(&mut super::TextWriter::new(self, x, y, color), text).unwrap()
    }
    fn write_fmt(
        &mut self,
        x: u32,
        y: u32,
        color: super::Color,
        fmt: core::fmt::Arguments<'_>,
    ) -> core::fmt::Result {
        core::fmt::write(&mut super::TextWriter::new(self, x, y, color), fmt)
    }
}
