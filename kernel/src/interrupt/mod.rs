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
    let idt = &IDT;
    {
        fn addc<const ID: u8>(idt: &Idt) {
            idt.write(
                ID,
                Descriptor::new(
                    make_attr(DescriptorType::InterruptGate, 0, true, 0),
                    (handle_fault_with_code::<ID> as *const ()).addr() as u64,
                    KERNEL_CS,
                ),
            );
        }
        fn addn<const ID: u8>(idt: &Idt) {
            idt.write(
                ID,
                Descriptor::new(
                    make_attr(DescriptorType::InterruptGate, 0, true, 0),
                    (handle_fault_no_code::<ID> as *const ()).addr() as u64,
                    KERNEL_CS,
                ),
            );
        }
        addc::<0>(idt); // DE
        addc::<1>(idt); // BD
        addc::<3>(idt); // BP
        addc::<4>(idt); // OF
        addc::<5>(idt); // BR
        addc::<6>(idt); // UD
        addc::<7>(idt); // NM
        addc::<8>(idt); // DF
        addc::<10>(idt); // TS
        addc::<11>(idt); // NP
        addc::<12>(idt); // SS
        addc::<13>(idt); // GP
        addc::<14>(idt); // PF

        addn::<16>(idt); // MF
        addn::<17>(idt); // AC
        addn::<18>(idt); // MC
        addn::<19>(idt); // XM
        addn::<20>(idt); // VE
    }

    idt.load();
}

extern "x86-interrupt" fn handle_fault_with_code<const ID: u8>(frame: InterruptFrame, code: u64) {
    panic!("fault occured. id: {ID} code: {code} {frame:?}");
}

extern "x86-interrupt" fn handle_fault_no_code<const ID: u8>(frame: InterruptFrame) {
    panic!("fault occured. id: {ID} {frame:?}");
}
