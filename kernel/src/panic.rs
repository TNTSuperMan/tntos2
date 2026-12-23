use crate::{
    asm::stop,
    screen::{Color, SCREEN},
    utils::once::Once,
};

#[panic_handler]
fn on_panic(info: &core::panic::PanicInfo) -> ! {
    if let Some(screen) = Once::try_get(&SCREEN) {
        screen.write_rect(0, 0, screen.width, screen.height, Color::BLUE);
        screen.write_fmt(50, 50, Color::WHITE, format_args!(":(\ntntos2 {info}"));
    }

    stop()
}
