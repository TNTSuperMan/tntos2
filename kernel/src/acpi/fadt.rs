use crate::{acpi::header::DescriptionHeader, utils::once::Once};

pub static FADT: Once<&'static Fadt> = Once::new();

#[repr(C, packed)]
pub struct Fadt {
    pub header: DescriptionHeader,
    reserved1: [u8; 40],
    pub pm_tmr_blk: u32,
    reserved2: [u8; 32],
    pub flags: u32,
    reserved3: [u8; 160],
}
