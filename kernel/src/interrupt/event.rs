use crate::{
    interrupt::{
        IDT,
        descriptor::{Descriptor, DescriptorType, make_attr},
        frame::InterruptFrame,
    },
    memory::KERNEL_CS,
    message::{Message, push_msg_in_irq},
    timer::hard::on_interrupt_timer,
};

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
    let _ = push_msg_in_irq(Message::IrqEvent(Event::Xhci));
    notify_end_of_interrupt();
}
extern "x86-interrupt" fn handle_timer(_frame: InterruptFrame) {
    on_interrupt_timer();
    let _ = push_msg_in_irq(Message::IrqEvent(Event::Timer));
    notify_end_of_interrupt();
}
