use core::{cell::*, ops::*};

/// SAFETY: tntos2は常にシングルスレッドなのでほぼ全部Sync/Sendのはず

pub struct Once<T> {
    cell: OnceCell<T>,
}
unsafe impl<T> Sync for Once<T> {}
unsafe impl<T> Send for Once<T> {}
impl<T> Once<T> {
    pub const fn new() -> Self {
        Self {
            cell: OnceCell::new(),
        }
    }
    pub fn try_init(&self, value: T) -> Result<(), T> {
        self.cell.set(value)
    }
    pub fn try_get(&self) -> Option<&T> {
        self.cell.get()
    }
}
impl<T> Deref for Once<T> {
    type Target = T;
    fn deref(&self) -> &T {
        self.try_get().expect("attempt to get uninit Once<T>")
    }
}
