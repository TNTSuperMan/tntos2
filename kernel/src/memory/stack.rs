use core::{cell::UnsafeCell, mem::MaybeUninit};

#[repr(C, align(16))]
struct KibBlock([u8; 1024]);

#[repr(C, align(16))]
pub struct Stack<const KIB: usize>(UnsafeCell<MaybeUninit<[KibBlock; KIB]>>);
impl<const KIB: usize> Stack<KIB> {
    #[allow(unused)]
    pub const ZEROED: Self = Stack(UnsafeCell::new(MaybeUninit::zeroed()));
    pub const UNINIT: Self = Stack(UnsafeCell::new(MaybeUninit::uninit()));

    pub fn top(stack: *mut Self) -> *mut u8 {
        unsafe { stack.add(1).cast() }
    }
}
