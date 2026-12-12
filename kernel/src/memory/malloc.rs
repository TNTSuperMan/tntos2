use core::{
    alloc::{AllocError, Allocator, GlobalAllocator, Layout, StaticAllocator},
    ptr::NonNull,
};

use crate::memory::manager::{BYTES_PER_FRAME, Frames, MEMORY_MANAGER};

#[repr(C)]
struct FreeBlock {
    next: *mut FreeBlock,
    size: usize,
}

#[repr(C)]
struct AllocatedBlockHeader {
    start: usize,
    end: usize,
}

const BLOCK_HEADER_SIZE: usize = size_of::<AllocatedBlockHeader>();

fn align_up(value: usize, align: usize) -> Option<usize> {
    value.checked_add(align - 1).map(|v| v & !(align - 1))
}

struct SimpleMalloc {
    free_head: *mut FreeBlock,
}
unsafe impl Send for SimpleMalloc {}

impl SimpleMalloc {
    const fn new() -> Self {
        Self {
            free_head: core::ptr::null_mut(),
        }
    }

    fn add_free_block(&mut self, start: usize, size: usize) {
        if size < BLOCK_HEADER_SIZE {
            return;
        }
        let end = match start.checked_add(size) {
            Some(end) => end,
            None => return,
        };
        let size = end - start;

        let node = start as *mut FreeBlock;
        unsafe {
            node.write(FreeBlock {
                next: core::ptr::null_mut(),
                size,
            });
        }

        let mut link = &mut self.free_head;
        while !(*link).is_null() {
            let current = *link;
            if node.addr() < current.addr() {
                break;
            }
            link = unsafe { &mut (*current).next };
        }
        unsafe {
            (*node).next = *link;
            *link = node;
        }
        self.coalesce_free_blocks();
    }

    fn coalesce_free_blocks(&mut self) {
        let mut current = self.free_head;
        while !current.is_null() {
            let next = unsafe { (*current).next };
            if next.is_null() {
                break;
            }

            let current_end = match unsafe { (*current).size }.checked_add(current.addr()) {
                Some(end) => end,
                None => break,
            };
            if current_end == next.addr() {
                unsafe {
                    (*current).size = match (*next).size.checked_add(next.addr() - current.addr()) {
                        Some(size) => size,
                        None => break,
                    };
                    (*current).next = (*next).next;
                }
            } else {
                current = next;
            }
        }
    }

    fn grow(&mut self, layout: Layout) -> Result<Frames, AllocError> {
        if layout.align() > BYTES_PER_FRAME {
            return Err(AllocError);
        }
        let needed = layout
            .size()
            .checked_add(BLOCK_HEADER_SIZE)
            .and_then(|size| size.checked_add(layout.align()))
            .ok_or(AllocError)?;
        let page_count = needed.div_ceil(BYTES_PER_FRAME);
        MEMORY_MANAGER.lock().allocate(page_count).ok_or(AllocError)
    }

    fn alloc(&mut self, layout: Layout) -> Result<NonNull<[u8]>, AllocError> {
        if layout.size() == 0 {
            let ptr = NonNull::dangling();
            return Ok(NonNull::slice_from_raw_parts(ptr, 0));
        }
        if layout.align() > BYTES_PER_FRAME {
            return Err(AllocError);
        }

        let mut previous: *mut *mut FreeBlock = &mut self.free_head;
        let mut current = self.free_head;

        while !current.is_null() {
            let block_start = current.addr();
            let block_end = block_start
                .checked_add(unsafe { (*current).size })
                .ok_or(AllocError)?;

            let payload = align_up(
                block_start
                    .checked_add(BLOCK_HEADER_SIZE)
                    .ok_or(AllocError)?,
                layout.align(),
            )
            .ok_or(AllocError)?;
            let header = payload.checked_sub(BLOCK_HEADER_SIZE).ok_or(AllocError)?;
            let allocation_end = payload
                .checked_add(layout.size())
                .and_then(|end| align_up(end, BLOCK_HEADER_SIZE))
                .ok_or(AllocError)?;

            if allocation_end <= block_end {
                let next = unsafe { (*current).next };
                unsafe {
                    *previous = next;
                }

                if header > block_start {
                    self.add_free_block(block_start, header - block_start);
                }
                if allocation_end < block_end {
                    self.add_free_block(allocation_end, block_end - allocation_end);
                }

                unsafe {
                    (header as *mut AllocatedBlockHeader).write(AllocatedBlockHeader {
                        start: block_start,
                        end: allocation_end,
                    });
                }
                let ptr = NonNull::new(payload as *mut u8).ok_or(AllocError)?;
                return Ok(NonNull::slice_from_raw_parts(ptr, layout.size()));
            }

            previous = unsafe { &mut (*current).next };
            current = unsafe { (*current).next };
        }

        let frames = self.grow(layout)?;
        let start = frames.as_ptr().addr();
        let size = frames.bytes_len();
        self.add_free_block(start, size);
        self.alloc(layout)
    }

    fn dealloc(&mut self, ptr: NonNull<u8>, _layout: Layout) {
        let payload = ptr.as_ptr().addr();
        let header = match payload.checked_sub(BLOCK_HEADER_SIZE) {
            Some(header) => header,
            None => return,
        };
        let block = unsafe { &*(header as *const AllocatedBlockHeader) };
        if block.start > header
            || block.end <= header
            || block.end.checked_sub(block.start).is_none()
        {
            return;
        }
        self.add_free_block(block.start, block.end - block.start);
    }
}

static GLOBAL_LOCK: spin::Once<spin::Mutex<SimpleMalloc>> = spin::Once::new();

struct Global;
unsafe impl Allocator for Global {
    fn allocate(&self, layout: Layout) -> Result<NonNull<[u8]>, AllocError> {
        GLOBAL_LOCK
            .try_call_once(|| Ok::<_, AllocError>(spin::Mutex::new(SimpleMalloc::new())))?
            .lock()
            .alloc(layout)
    }
    unsafe fn deallocate(&self, ptr: NonNull<u8>, layout: Layout) {
        GLOBAL_LOCK
            .try_call_once(|| Ok::<_, AllocError>(spin::Mutex::new(SimpleMalloc::new())))
            .expect("allocator not initialized")
            .lock()
            .dealloc(ptr, layout);
    }
    unsafe fn grow(
        &self,
        ptr: NonNull<u8>,
        old_layout: Layout,
        new_layout: Layout,
    ) -> Result<NonNull<[u8]>, AllocError> {
        let allocation = self.allocate(new_layout)?;
        let copy_len = old_layout.size().min(new_layout.size());
        unsafe {
            core::ptr::copy_nonoverlapping(
                ptr.as_ptr(),
                allocation.cast::<u8>().as_ptr(),
                copy_len,
            );
        }
        unsafe { self.deallocate(ptr, old_layout) };
        Ok(allocation)
    }
    unsafe fn shrink(
        &self,
        ptr: NonNull<u8>,
        old_layout: Layout,
        new_layout: Layout,
    ) -> Result<NonNull<[u8]>, AllocError> {
        if new_layout.size() >= old_layout.size() {
            return Ok(NonNull::slice_from_raw_parts(ptr, new_layout.size()));
        }
        let allocation = self.allocate(new_layout)?;
        unsafe {
            core::ptr::copy_nonoverlapping(
                ptr.as_ptr(),
                allocation.cast::<u8>().as_ptr(),
                new_layout.size(),
            );
        }
        unsafe { self.deallocate(ptr, old_layout) };
        Ok(allocation)
    }
}
unsafe impl StaticAllocator for Global {}
unsafe impl GlobalAllocator for Global {}

#[global_allocator]
static GLOBAL: Global = Global;
