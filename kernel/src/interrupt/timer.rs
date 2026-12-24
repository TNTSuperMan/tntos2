use super::{
    descriptor::{Descriptor, DescriptorType, make_attr},
    frame::InterruptFrame,
};
use crate::{
    apic::LAPIC_TIMER_INTVEC,
    interrupt::event::{EVENTS_QUEUE, Event},
    memory::KERNEL_CS,
};

pub fn init_timer_interrupt() {
    super::IDT.write(
        LAPIC_TIMER_INTVEC,
        Descriptor::new(
            make_attr(DescriptorType::InterruptGate, 0, true, 0),
            handle_timer as *const () as u64,
            KERNEL_CS,
        ),
    )
}

extern "x86-interrupt" fn handle_timer(_frame: InterruptFrame) {
    EVENTS_QUEUE.try_lock_without_irqguard().map(|mut queue| {
        queue.push_back(Event::Timer);
    });
    unsafe {
        // notify end of interrupt
        core::ptr::without_provenance_mut::<u32>(0xfee000b0).write_volatile(0)
    }
}
