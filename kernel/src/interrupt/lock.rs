use crate::asm::{disable_int, enable_int};
use core::{
    cell::UnsafeCell,
    sync::atomic::{AtomicBool, AtomicUsize, Ordering},
};

static GUARD_COUNT: AtomicUsize = AtomicUsize::new(0);

pub struct IrqGuard(());
impl IrqGuard {
    pub fn new() -> Self {
        disable_int();
        GUARD_COUNT.fetch_add(1, Ordering::Relaxed);
        Self(())
    }
}
impl Drop for IrqGuard {
    fn drop(&mut self) {
        if GUARD_COUNT.fetch_sub(1, Ordering::Release) == 1 {
            enable_int();
        }
    }
}

#[allow(unused)]
pub struct Mutex<T> {
    locked: AtomicBool,
    cell: UnsafeCell<T>,
}
unsafe impl<T: Send> Sync for Mutex<T> {}
#[allow(unused)]
impl<T> Mutex<T> {
    pub const fn new(value: T) -> Self {
        Self {
            locked: AtomicBool::new(false),
            cell: UnsafeCell::new(value),
        }
    }
    pub fn lock(&self) -> Option<MutexGuard<'_, T>> {
        if self
            .locked
            .compare_exchange(false, true, Ordering::Acquire, Ordering::Relaxed)
            .is_ok()
        {
            Some(MutexGuard {
                inner: self,
                _irq: IrqGuard::new(),
            })
        } else {
            None
        }
    }
}
pub struct MutexGuard<'a, T> {
    inner: &'a Mutex<T>,
    _irq: IrqGuard,
}
impl<'a, T> core::ops::Deref for MutexGuard<'a, T> {
    type Target = T;
    fn deref(&self) -> &T {
        unsafe { self.inner.cell.as_ref_unchecked() }
    }
}
impl<'a, T> core::ops::DerefMut for MutexGuard<'a, T> {
    fn deref_mut(&mut self) -> &mut T {
        unsafe { self.inner.cell.as_mut_unchecked() }
    }
}
impl<'a, T> Drop for MutexGuard<'a, T> {
    fn drop(&mut self) {
        self.inner.locked.store(false, Ordering::Release);
    }
}
