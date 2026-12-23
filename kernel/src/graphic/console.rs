use super::{
    Color, PixelWriter,
    font::write_ascii,
    screen::{OPTIONS, ScreenWriter},
};
use core::fmt;

const CONSOLE_PADDING: u32 = 8;
const CONSOLE_FORE: Color = Color::BLACK;
const CONSOLE_BACK: Color = Color::WHITE;

static CURSOR_POS: spin::Mutex<(u32, u32)> = spin::Mutex::new((CONSOLE_PADDING, CONSOLE_PADDING));

pub struct ConsoleLock<'lock> {
    cursor: spin::MutexGuard<'lock, (u32, u32)>,
}
impl<'lock> ConsoleLock<'lock> {
    pub fn lock() -> ConsoleLock<'static> {
        ConsoleLock {
            cursor: CURSOR_POS.lock(),
        }
    }
    pub fn next_line(&mut self) {
        self.cursor.0 = CONSOLE_PADDING;
        self.cursor.1 += 16;
        if self.cursor.1 > OPTIONS.vertical_resolution - CONSOLE_PADDING - 16 {
            self.cursor.1 = CONSOLE_PADDING;
        }
        ScreenWriter.write_rect(
            CONSOLE_PADDING,
            self.cursor.1,
            OPTIONS.horizontal_resolution - CONSOLE_PADDING * 2,
            32,
            CONSOLE_BACK,
        );
    }
}
impl<'lock> fmt::Write for ConsoleLock<'lock> {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        for c in s.chars() {
            self.write_char(c)?;
        }
        Ok(())
    }
    fn write_char(&mut self, c: char) -> fmt::Result {
        if !c.is_whitespace() {
            write_ascii(
                &mut ScreenWriter,
                self.cursor.0,
                self.cursor.1,
                CONSOLE_FORE,
                if c.is_ascii() { c as u8 } else { b'?' },
            );
        }
        if c == '\n' {
            self.next_line();
        } else {
            self.cursor.0 += 8;
            if self.cursor.0 > OPTIONS.horizontal_resolution - CONSOLE_PADDING - 8 {
                self.next_line();
            }
        }
        Ok(())
    }
}

#[macro_export]
macro_rules! print {
    ($($args:tt)*) => {{
        core::fmt::Write::write_fmt(&mut $crate::graphic::console::ConsoleLock::lock(), format_args!($($args)*)).unwrap();
    }};
}
#[macro_export]
macro_rules! println {
    () => {{
        $crate::graphic::console::ConsoleLock::lock().next_line();
    }};
    ($($args:tt)*) => {{
        let mut lock = $crate::graphic::console::ConsoleLock::lock();
        core::fmt::Write::write_fmt(&mut lock, format_args!($($args)*)).unwrap();
        lock.next_line();
    }};
}
