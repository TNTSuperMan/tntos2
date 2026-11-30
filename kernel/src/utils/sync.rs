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
    pub fn try_init(this: &Once<T>, value: T) -> Result<(), T> {
        this.cell.set(value)
    }
    pub fn try_get(this: &Once<T>) -> Option<&T> {
        this.cell.get()
    }
}
impl<T> Deref for Once<T> {
    type Target = T;
    fn deref(&self) -> &T {
        Once::try_get(self).expect("attempt to get uninit Once<T>")
    }
}
