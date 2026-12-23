use crate::{
    asm::stop,
    graphic::{
        Color, PixelWriter,
        screen::{OPTIONS, ScreenWriter},
    },
    utils::once::Once,
};

#[panic_handler]
fn on_panic(info: &core::panic::PanicInfo) -> ! {
    if Once::try_get(&OPTIONS).is_some() {
        ScreenWriter.write_rect(
            0,
            0,
            OPTIONS.horizontal_resolution,
            OPTIONS.vertical_resolution,
            Color::BLUE,
        );
        let _ = ScreenWriter.write_fmt(50, 50, Color::WHITE, format_args!(":(\ntntos2 {info}"));
    }

    stop()
}
