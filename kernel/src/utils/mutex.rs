use crate::interrupt::IrqGuard;
use core::{
    cell::UnsafeCell,
    ops,
    sync::atomic::{AtomicBool, Ordering},
};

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
    pub fn lock(&self) -> MutexGuard<'_, T> {
        self.try_lock().expect("attempt to double lock")
    }
    pub fn try_lock(&self) -> Option<MutexGuard<'_, T>> {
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
impl<'a, T> ops::Deref for MutexGuard<'a, T> {
    type Target = T;
    fn deref(&self) -> &T {
        unsafe { self.inner.cell.as_ref_unchecked() }
    }
}
impl<'a, T> ops::DerefMut for MutexGuard<'a, T> {
    fn deref_mut(&mut self) -> &mut T {
        unsafe { self.inner.cell.as_mut_unchecked() }
    }
}
impl<'a, T> Drop for MutexGuard<'a, T> {
    fn drop(&mut self) {
        self.inner.locked.store(false, Ordering::Release);
    }
}
