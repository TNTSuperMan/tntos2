use core::{
    alloc::{AllocError, Allocator, GlobalAllocator, Layout, StaticAllocator},
    ptr::NonNull,
};

mod inner;

static GLOBAL_LOCK: spin::Mutex<inner::Malloc> = spin::Mutex::new(inner::Malloc::new());

struct Global;
unsafe impl Allocator for Global {
    fn allocate(&self, layout: Layout) -> Result<NonNull<[u8]>, AllocError> {
        if layout.size() == 0 {
            Ok(NonNull::slice_from_raw_parts(NonNull::dangling(), 0))
        } else {
            GLOBAL_LOCK.lock().alloc(layout)
        }
    }
    unsafe fn deallocate(&self, ptr: NonNull<u8>, _layout: Layout) {
        GLOBAL_LOCK.lock().dealloc(ptr);
    }
}
unsafe impl StaticAllocator for Global {}
unsafe impl GlobalAllocator for Global {}

#[global_allocator]
static GLOBAL: Global = Global;
