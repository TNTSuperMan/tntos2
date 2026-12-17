use super::{
    descriptor::{Descriptor, DescriptorType, make_attr},
    frame::InterruptFrame,
};
use crate::{interrupt::event::Event, memory::KERNEL_CS, xhc::XHCI_INTERRUPT_VEC};

pub fn init_xhci_interrupt() {
    super::IDT.write(
        XHCI_INTERRUPT_VEC,
        Descriptor::new(
            make_attr(DescriptorType::InterruptGate, 0, true, 0),
            handle_xhci as *const () as u64,
            KERNEL_CS,
        ),
    )
}

extern "x86-interrupt" fn handle_xhci(_frame: InterruptFrame) {
    super::event::EVENTS_QUEUE.lock().push_back(Event::Xhci);
    unsafe {
        // notify end of interrupt
        core::ptr::without_provenance_mut::<u32>(0xfee000b0).write_volatile(0)
    }
}
