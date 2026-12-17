use crate::memory::manager::{BYTES_PER_FRAME, MEMORY_MANAGER};
use core::{
    alloc::{AllocError, Layout},
    ptr::NonNull,
};

#[repr(C)]
struct FreeBlock {
    next: Option<NonNull<FreeBlock>>,
    size: usize,
}
struct BlockHeader {
    allocations: NonNull<[u8]>,
}

pub struct Malloc {
    free_head: Option<NonNull<FreeBlock>>,
}
unsafe impl Send for Malloc {}
impl Malloc {
    pub const fn new() -> Self {
        Malloc { free_head: None }
    }
    /// SAFETY: `start`は`FreeBlock`と同等のアライメント(8byte)を持つ必要があります
    fn add_free_block(&mut self, start: NonNull<u8>, size: usize) {
        if size < size_of::<BlockHeader>() {
            return;
        }
        let node: NonNull<FreeBlock> = start.cast();
        unsafe {
            node.write(FreeBlock { next: None, size });
        }

        let mut link = NonNull::from_mut(&mut self.free_head);
        while let Some(current) = unsafe { link.read() } {
            if node.addr() < current.addr() {
                break;
            }
            // FreeBlockはrepr(C)付けておりnextが常に先頭になるので
            // 実質的に`link = &mut current.next`みたいになります
            link = current.cast();
        }
        unsafe {
            // 構図: link -> node -> link.next(元)
            node.write(FreeBlock {
                next: link.replace(Some(node)),
                size,
            });
        }
        self.coalesce_free_blocks();
    }
    fn coalesce_free_blocks(&mut self) {
        let Some(mut curr) = self.free_head else {
            return;
        };
        loop {
            let curr_block = unsafe { curr.read() };
            let Some(next) = curr_block.next else {
                break;
            };

            if curr.addr().get() + curr_block.size == next.addr().get() {
                let next_block = unsafe { next.read() };
                unsafe {
                    curr.write(FreeBlock {
                        next: next_block.next,
                        size: curr_block.size + next_block.size,
                    });
                }
            } else {
                curr = next;
            }
        }
    }
    pub fn alloc(&mut self, layout: Layout) -> Result<NonNull<[u8]>, AllocError> {
        fn align_up(ptr: NonNull<u8>, align: usize) -> NonNull<u8> {
            unsafe { ptr.byte_add(ptr.align_offset(align)) }
        }

        let mut previous: NonNull<Option<NonNull<FreeBlock>>> =
            NonNull::from_mut(&mut self.free_head);
        let mut current = self.free_head;

        while let Some(block_ptr) = current {
            let block_start = block_ptr.cast::<u8>();
            let block_meta = unsafe { block_ptr.read() };
            let block_end = unsafe { block_start.byte_add(block_meta.size) };

            let align = layout.align().max(align_of::<BlockHeader>());
            let payload = align_up(
                unsafe { block_start.byte_add(size_of::<BlockHeader>()) },
                align,
            );
            let header: NonNull<BlockHeader> =
                unsafe { payload.byte_sub(size_of::<BlockHeader>()) }.cast();
            let allocation_end = align_up(
                unsafe {
                    payload
                        .byte_add(size_of::<BlockHeader>())
                        .byte_add(layout.size())
                },
                align,
            );

            if allocation_end <= block_end {
                let next = block_meta.next;
                unsafe {
                    previous.write(next);
                }

                if header.cast() > block_start {
                    self.add_free_block(
                        block_start,
                        header.addr().get() - block_start.addr().get(),
                    );
                }
                if allocation_end < block_end {
                    self.add_free_block(
                        allocation_end,
                        block_end.addr().get() - allocation_end.addr().get(),
                    );
                }

                unsafe {
                    header.write(BlockHeader {
                        allocations: block_start
                            .cast_slice(allocation_end.addr().get() - block_start.addr().get()),
                    });
                }
                return Ok(payload.cast_slice(layout.size()));
            }
            // FreeBlockはrepr(C)付けておりnextが常に先頭になるので
            // 実質的に`previous = &mut block_ptr.next`みたいになります
            previous = block_ptr.cast();
            current = block_meta.next;
        }
        self.grow(layout)?;
        self.alloc(layout)
    }
    fn grow(&mut self, layout: Layout) -> Result<(), AllocError> {
        let padded_size = layout.size() + size_of::<BlockHeader>() + layout.align();
        let pages = padded_size.div_ceil(BYTES_PER_FRAME);
        crate::println!("malloc: grow {pages} pages");
        let frames = MEMORY_MANAGER.lock().allocate(pages).ok_or(AllocError)?;

        self.add_free_block(
            NonNull::new(frames.as_ptr().cast_mut()).unwrap(),
            frames.bytes_len(),
        );
        Ok(())
    }
    pub fn dealloc(&mut self, payload: NonNull<u8>) {
        let header: BlockHeader =
            unsafe { payload.byte_sub(size_of::<BlockHeader>()).cast().read() };
        self.add_free_block(header.allocations.cast(), header.allocations.len());
    }
}
