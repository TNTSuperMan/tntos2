use crate::memory::KERNEL_CS;

use super::{
    descriptor::{Descriptor, DescriptorType, make_attr},
    frame::InterruptFrame,
};

pub fn init_xhci_interrupt() {
    //todo subscribe msi
    super::IDT.write(
        0x40,
        Descriptor::new(
            make_attr(DescriptorType::InterruptGate, 0, true, 0),
            handle_xhci as *const () as u64,
            KERNEL_CS,
        ),
    )
}

extern "x86-interrupt" fn handle_xhci(_frame: InterruptFrame) {
    crate::println!("interrupt");
    crate::xhc::poll_xhc();
    if let Some(ev) = crate::xhc::try_read_input() {
        crate::println!("{ev:?}");
    }
    unsafe {
        // notify end of interrupt
        core::ptr::without_provenance_mut::<u32>(0xfee000b0).write_volatile(0)
    }
}
