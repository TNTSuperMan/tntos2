use crate::memory::segment::{
    descriptor::{DescriptorType, SegmentDescriptor},
    table::Gdt,
};

mod descriptor;
mod table;

static GDT: Gdt = Gdt::new();

pub fn init() {
    GDT.write(0, SegmentDescriptor::ZERO);
    GDT.write(
        1,
        SegmentDescriptor::new(DescriptorType::ExecuteRead, 0, 0, 0xFFFFF, true),
    );
    GDT.write(
        2,
        SegmentDescriptor::new(DescriptorType::ReadWrite, 0, 0, 0xFFFFF, false),
    );

    Gdt::load(&GDT);
}
