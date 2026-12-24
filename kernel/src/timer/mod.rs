use crate::interrupt::event::Event;
use core::{
    ptr::without_provenance_mut,
    sync::atomic::{AtomicUsize, Ordering},
    time::Duration,
};

const LVT_TIMER: *mut u32 = without_provenance_mut(0xFEE0_0320);
const INITIAL_COUNT: *mut u32 = without_provenance_mut(0xFEE0_0380);
const CURRENT_COUNT: *mut u32 = without_provenance_mut(0xFEE0_0390);
const DIVICE_CONFIG: *mut u32 = without_provenance_mut(0xFEE0_03E0);

static TICK: AtomicUsize = AtomicUsize::new(0);
static TICK_PER_SEC: AtomicUsize = AtomicUsize::new(1000);

pub fn init() {
    unsafe {
        DIVICE_CONFIG.write_volatile(0b1011); // 1:1
        LVT_TIMER.write_volatile(0b010 << 16 | Event::Timer as u8 as u32); // not-masked, periodic
        INITIAL_COUNT.write_volatile(0x1000000);
    }
}
pub fn current_tick() -> usize {
    TICK.load(Ordering::Acquire)
}
pub fn sync_tick_per_sec(sample: Duration) -> usize {
    let start = current_tick();
    crate::acpi::busy_wait(sample);
    let end = current_tick();
    let ticks = end - start;

    let tps_f = (ticks as f64) / sample.as_secs_f64();
    let tps = tps_f as usize;
    TICK_PER_SEC.store(tps, Ordering::Release);
    tps
}
pub fn on_interrupt_timer() {
    TICK.fetch_add(1, Ordering::Release);
}
