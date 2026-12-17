use crate::asm::{disable_int, enable_int};
use core::sync::atomic::{AtomicUsize, Ordering};

static GUARD_COUNT: AtomicUsize = AtomicUsize::new(0);

pub struct IrqGuard(());
impl IrqGuard {
    pub fn new() -> Self {
        disable_int();
        GUARD_COUNT.fetch_add(1, Ordering::Relaxed);
        Self(())
    }
}
impl Drop for IrqGuard {
    fn drop(&mut self) {
        if GUARD_COUNT.fetch_sub(1, Ordering::Release) == 1 {
            enable_int();
        }
    }
}
