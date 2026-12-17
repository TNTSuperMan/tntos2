pub struct Once<T> {
    cell: spin::Once<T>,
}
impl<T> Once<T> {
    pub const fn new() -> Self {
        Self {
            cell: spin::Once::new(),
        }
    }
    pub fn init(this: &Once<T>, value: T) {
        this.cell.call_once(|| value);
    }
    pub fn try_get(this: &Once<T>) -> Option<&T> {
        this.cell.get()
    }
}
impl<T> core::ops::Deref for Once<T> {
    type Target = T;
    fn deref(&self) -> &T {
        Once::try_get(self).expect("attempt to get uninit Once<T>")
    }
}
