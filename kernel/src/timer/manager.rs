use crate::timer::{current_tick, duration_to_ticks};
use core::time::Duration;

pub struct Timer {
    timeout: usize,
    data: u32,
}
impl Timer {
    pub fn from_native_tick(timeout: usize, data: u32) -> Timer {
        Timer { timeout, data }
    }
    pub fn from_duration(duration: Duration, data: u32) -> Timer {
        Timer::from_native_tick(current_tick() + duration_to_ticks(duration), data)
    }
    pub fn data(&self) -> u32 {
        self.data
    }
}
impl PartialEq for Timer {
    fn eq(&self, other: &Self) -> bool {
        self.timeout == other.timeout
    }
}
impl Eq for Timer {}
impl PartialOrd for Timer {
    fn partial_cmp(&self, other: &Self) -> Option<core::cmp::Ordering> {
        Some(self.cmp(other))
    }
}
impl Ord for Timer {
    fn cmp(&self, other: &Self) -> core::cmp::Ordering {
        other.timeout.cmp(&self.timeout)
    }
}

pub struct TimerManager {
    timers: alloc::collections::BinaryHeap<Timer>,
}
impl TimerManager {
    pub const fn new() -> TimerManager {
        TimerManager {
            timers: alloc::collections::BinaryHeap::new(),
        }
    }
    pub fn add(&mut self, timer: Timer) {
        self.timers.push(timer);
    }
    pub fn handle_tick(&mut self, mut on_timeout: impl FnMut(Timer)) {
        let curr_tick = current_tick();
        loop {
            match self.timers.peek() {
                Some(timer) if timer.timeout <= curr_tick => on_timeout(self.timers.pop().unwrap()),
                _ => break,
            }
        }
    }
}
