use crate::utils::mutex::Mutex;
use alloc::collections::VecDeque;

pub static EVENTS_QUEUE: Mutex<VecDeque<Event>> = Mutex::new(VecDeque::new());

#[derive(Clone, Debug)]
pub enum Event {
    Xhci,
    Timer,
}
