use crate::{
    interrupt::{
        descriptor::{Descriptor, DescriptorType, make_attr},
        exception::get_exception_handlers,
        table::Idt,
    },
    memory::KERNEL_CS,
};

#[allow(unused)]
pub use lock::{IrqGuard, Mutex};

mod descriptor;
mod exception;
mod frame;
mod lock;
mod table;
mod xhci;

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
    Idt::load(&IDT);
}
