use crate::{
    interrupt::{
        descriptor::{Descriptor, DescriptorType, Idt, make_attr},
        exception::get_exception_handlers,
    },
    memory::KERNEL_CS,
};

mod descriptor;
pub mod event;
mod exception;
mod frame;
mod lock;
mod timer;
mod xhci;
pub use lock::IrqGuard;

static IDT: Idt = Idt::new();

pub fn init() {
    for (i, handle) in get_exception_handlers().iter().copied().enumerate() {
        IDT.write(
            i as u8,
            Descriptor::new(
                make_attr(DescriptorType::InterruptGate, 0, true, 0),
                handle,
                KERNEL_CS,
            ),
        );
    }
    xhci::init_xhci_interrupt();
    timer::init_timer_interrupt();
    Idt::load(&IDT);
    crate::asm::enable_int();
}
