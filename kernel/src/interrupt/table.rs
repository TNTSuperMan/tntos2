use crate::interrupt::descriptor::Descriptor;
use core::{cell::UnsafeCell, marker::PhantomPinned};

// SAFETY: Idt構造体は自身への参照を返さないのでまあまあ安全だと思う

#[repr(transparent)]
pub struct Idt {
    table: UnsafeCell<[Descriptor; Idt::LEN]>,
    _pin: PhantomPinned,
}
unsafe impl Sync for Idt {}
impl Idt {
    pub const LEN: usize = 256;
    pub const fn new() -> Self {
        Idt {
            table: UnsafeCell::new([Descriptor::ZEROED; Idt::LEN]),
            _pin: PhantomPinned,
        }
    }
    pub fn as_ptr(&self) -> *mut Descriptor {
        self.table.get().cast()
    }
    pub fn write(&self, index: u8, desc: Descriptor) {
        unsafe {
            // SAFETY: indexはu8のため常に256(Idt::LEN)未満であり、常に領域内
            self.as_ptr().add(index as usize).write(desc);
        }
    }
    pub fn load(this: &'static Self) {
        #[repr(C, packed)]
        struct Idtr {
            limit: u16,
            offset: u64,
        }
        let idtr = Idtr {
            limit: (size_of::<Self>() - 1)
                .try_into()
                .expect("too big idt size"),
            offset: this.as_ptr().addr() as u64,
        };
        unsafe { core::arch::asm!("lidt [rax]", in("rax") &idtr) }
    }
}
