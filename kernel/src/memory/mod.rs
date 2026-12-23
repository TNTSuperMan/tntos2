use crate::asm::{set_csss, set_ds_all};

mod malloc;
pub mod manager;
mod paging;
mod segment;
mod stack;
pub mod uefi_mmap;
pub use stack::Stack;

pub const KERNEL_CS: u16 = 1 << 3;
pub const KERNEL_SS: u16 = 2 << 3;

pub fn init() {
    segment::init();
    set_ds_all(0);
    set_csss(KERNEL_CS, KERNEL_SS);
    paging::setup_identity_page_table();
    manager::init();
}
