use core::{cell::UnsafeCell, marker::PhantomPinned};

use crate::memory::segment::descriptor::SegmentDescriptor;

#[repr(transparent)]
pub struct Gdt {
    inner: UnsafeCell<[SegmentDescriptor; Gdt::LEN]>,
    _pin: PhantomPinned,
}
unsafe impl Sync for Gdt {}
impl Gdt {
    pub const LEN: usize = 3;
    pub const fn new() -> Self {
        Self {
            inner: UnsafeCell::new([SegmentDescriptor::ZERO; Gdt::LEN]),
            _pin: PhantomPinned,
        }
    }
    pub fn write(&self, index: usize, desc: SegmentDescriptor) {
        if index < Gdt::LEN {
            unsafe {
                // SAFETY: indexが範囲内にあることは検証しました
                self.inner
                    .get()
                    .cast::<SegmentDescriptor>()
                    .add(index)
                    .write(desc);
            }
        } else {
            panic!("out of range write gdt")
        }
    }
    pub fn load(this: &'static Self) {
        #[repr(C, packed)]
        struct Gdtr {
            limit: u16,
            offset: u64,
        }
        let gdtr = Gdtr {
            limit: (size_of::<Gdt>() - 1).try_into().expect("too big gdt"),
            offset: this.inner.get().addr() as u64,
        };
        unsafe { core::arch::asm!("lgdt [rax]", in("rax") &gdtr) }
    }
}
