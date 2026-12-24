pub mod hard;
pub mod manager;
pub use hard::current_tick;

// use crate::{timer::manager::TimerManager, utils::mutex::Mutex};
use core::{
    sync::atomic::{AtomicUsize, Ordering},
    time::Duration,
};

// pub static TIMER_MANAGER: Mutex<TimerManager> = Mutex::new(TimerManager::new());

pub fn init() {
    hard::init();
}

static TICK_PER_SEC: AtomicUsize = AtomicUsize::new(1000);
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
pub fn duration_to_ticks(duration: Duration) -> usize {
    (duration.as_secs_f64() * TICK_PER_SEC.load(Ordering::Acquire) as f64) as usize
}
