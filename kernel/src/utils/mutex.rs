use crate::interrupt::IrqGuard;
use core::ops;

pub struct Mutex<T> {
    inner: spin::Mutex<T>,
}
impl<T> Mutex<T> {
    pub const fn new(value: T) -> Self {
        Self {
            inner: spin::Mutex::new(value),
        }
    }
    pub fn try_lock_without_irqguard(&self) -> Option<spin::MutexGuard<'_, T>> {
        self.inner.try_lock()
    }
    pub fn lock(&self) -> MutexGuard<'_, T> {
        self.try_lock().expect("attempt to double lock")
    }
    pub fn try_lock(&self) -> Option<MutexGuard<'_, T>> {
        self.inner.try_lock().map(|guard| MutexGuard {
            guard,
            _irq: IrqGuard::new(),
        })
    }
}
pub struct MutexGuard<'a, T> {
    guard: spin::MutexGuard<'a, T>,
    _irq: IrqGuard,
}
impl<'a, T> ops::Deref for MutexGuard<'a, T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.guard
    }
}
impl<'a, T> ops::DerefMut for MutexGuard<'a, T> {
    fn deref_mut(&mut self) -> &mut T {
        &mut self.guard
    }
}
