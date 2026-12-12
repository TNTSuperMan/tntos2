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

fn align_up(value: usize, align: usize) -> usize {
    (value + align - 1) & !(align - 1)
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

            let current_end = unsafe { (*current).size } + current.addr();
            if current_end == next.addr() {
                unsafe {
                    (*current).size = (*next).size + next.addr() - current.addr();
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
        let needed = layout.size() + BLOCK_HEADER_SIZE + layout.align();
        let page_count = needed.div_ceil(BYTES_PER_FRAME);
        MEMORY_MANAGER.lock().allocate(page_count).ok_or(AllocError)
    }

    fn alloc(&mut self, layout: Layout) -> Result<NonNull<[u8]>, AllocError> {
        let mut previous: *mut *mut FreeBlock = &mut self.free_head;
        let mut current = self.free_head;

        while !current.is_null() {
            let block_start = current.addr();
            let block_end = block_start + unsafe { (*current).size };

            let payload = align_up(block_start + (BLOCK_HEADER_SIZE), layout.align());
            let header = payload - BLOCK_HEADER_SIZE;
            let allocation_end = align_up(payload + layout.size(), BLOCK_HEADER_SIZE);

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
        let header = payload - BLOCK_HEADER_SIZE;
        let block = unsafe { &*(header as *const AllocatedBlockHeader) };
        if block.start > header || block.end <= header {
            return;
        }
        self.add_free_block(block.start, block.end - block.start);
    }
}

static GLOBAL_LOCK: spin::LazyLock<spin::Mutex<SimpleMalloc>> =
    spin::LazyLock::new(|| spin::Mutex::new(SimpleMalloc::new()));

struct Global;
unsafe impl Allocator for Global {
    fn allocate(&self, layout: Layout) -> Result<NonNull<[u8]>, AllocError> {
        if layout.size() == 0 {
            Ok(NonNull::slice_from_raw_parts(NonNull::dangling(), 0))
        } else if layout.align() > BYTES_PER_FRAME {
            Err(AllocError)
        } else {
            GLOBAL_LOCK.lock().alloc(layout)
        }
    }
    unsafe fn deallocate(&self, ptr: NonNull<u8>, layout: Layout) {
        GLOBAL_LOCK.lock().dealloc(ptr, layout);
    }
}
unsafe impl StaticAllocator for Global {}
unsafe impl GlobalAllocator for Global {}

#[global_allocator]
static GLOBAL: Global = Global;
