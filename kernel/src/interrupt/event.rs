use crate::{
    interrupt::{
        IDT,
        descriptor::{Descriptor, DescriptorType, make_attr},
        frame::InterruptFrame,
    },
    memory::KERNEL_CS,
    timer::hard::on_interrupt_timer,
    utils::mutex::Mutex,
};
use alloc::collections::VecDeque;

pub static EVENTS_QUEUE: Mutex<VecDeque<Event>> = Mutex::new(VecDeque::new());

pub fn get_or_wait_event() -> Event {
    loop {
        if let Some(ev) = EVENTS_QUEUE
            .try_lock()
            .and_then(|mut queue| queue.pop_front())
        {
            return ev;
        }
        unsafe {
            core::arch::asm!("hlt");
        }
    }
}

#[derive(Clone, Debug)]
#[repr(C)]
pub enum Event {
    Xhci = 0x40,
    Timer = 0x41,
}

pub(super) fn init_event_handlers() {
    fn handle(vec: u8, handle: extern "x86-interrupt" fn(InterruptFrame)) {
        IDT.write(
            vec,
            Descriptor::new(
                make_attr(DescriptorType::InterruptGate, 0, true, 0),
                handle as *const () as u64,
                KERNEL_CS,
            ),
        );
    }

    handle(Event::Xhci as u8, handle_xhci);
    handle(Event::Timer as u8, handle_timer);
}

fn notify_end_of_interrupt() {
    unsafe { core::ptr::without_provenance_mut::<u32>(0xfee000b0).write_volatile(0) }
}

extern "x86-interrupt" fn handle_xhci(_frame: InterruptFrame) {
    if let Some(mut queue) = EVENTS_QUEUE.try_lock_without_irqguard() {
        queue.push_back(Event::Xhci);
    }
    notify_end_of_interrupt();
}
extern "x86-interrupt" fn handle_timer(_frame: InterruptFrame) {
    on_interrupt_timer();
    if let Some(mut queue) = EVENTS_QUEUE.try_lock_without_irqguard() {
        queue.push_back(Event::Timer);
    }
    notify_end_of_interrupt();
}
