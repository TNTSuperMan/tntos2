use crate::utils::mutex::Mutex;
use alloc::collections::VecDeque;

static QUEUE: Mutex<VecDeque<Message>> = Mutex::new(VecDeque::new());
pub enum Message {
    IrqEvent(crate::interrupt::event::Event),
}

pub fn push_msg(message: Message) -> Result<(), Message> {
    if let Some(mut queue) = QUEUE.try_lock() {
        queue.push_back(message);
        Ok(())
    } else {
        Err(message)
    }
}
pub fn push_msg_in_irq(message: Message) -> Result<(), Message> {
    if let Some(mut queue) = QUEUE.try_lock_without_irqguard() {
        queue.push_back(message);
        Ok(())
    } else {
        Err(message)
    }
}
pub fn pop_msg() -> Option<Message> {
    QUEUE.try_lock().and_then(|mut queue| queue.pop_front())
}
pub fn pop_msg_with_wait() -> Message {
    loop {
        match pop_msg() {
            Some(msg) => return msg,
            None => unsafe { core::arch::asm!("hlt") },
        }
    }
}
