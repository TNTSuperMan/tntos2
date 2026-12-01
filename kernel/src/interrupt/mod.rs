use crate::{
    interrupt::{
        descriptor::{Descriptor, DescriptorType, make_attr},
        frame::InterruptFrame,
        table::Idt,
    },
    memory::KERNEL_CS,
};

mod descriptor;
mod frame;
mod table;

static IDT: Idt = Idt::new();

pub fn init() {
    {
        fn addc<const ID: u8>() {
            IDT.write(
                ID,
                Descriptor::new(
                    make_attr(DescriptorType::InterruptGate, 0, true, 0),
                    (handle_fault_with_code::<ID> as *const ()).addr() as u64,
                    KERNEL_CS,
                ),
            );
        }
        fn addn<const ID: u8>() {
            IDT.write(
                ID,
                Descriptor::new(
                    make_attr(DescriptorType::InterruptGate, 0, true, 0),
                    (handle_fault_no_code::<ID> as *const ()).addr() as u64,
                    KERNEL_CS,
                ),
            );
        }
        addn::<0>(); // DE
        addn::<1>(); // BD
        addn::<3>(); // BP
        addn::<4>(); // OF
        addn::<5>(); // BR
        addn::<6>(); // UD
        addn::<7>(); // NM
        addc::<8>(); // DF

        addc::<10>(); // TS
        addc::<11>(); // NP
        addc::<12>(); // SS
        addc::<13>(); // GP
        addc::<14>(); // PF

        addn::<16>(); // MF
        addc::<17>(); // AC
        addn::<18>(); // MC
        addn::<19>(); // XM
        addn::<20>(); // VE
    }
    IDT.load();
}

extern "x86-interrupt" fn handle_fault_with_code<const ID: u8>(frame: InterruptFrame, code: u64) {
    panic!("fault occured. id: {ID} code: {code} {frame:?}");
}

extern "x86-interrupt" fn handle_fault_no_code<const ID: u8>(frame: InterruptFrame) {
    panic!("fault occured. id: {ID} {frame:?}");
}
