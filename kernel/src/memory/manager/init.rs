use uefi::mem::memory_map::MemoryMap;

use crate::memory::{
    manager::{
        MEMORY_MANAGER,
        manager::{BYTES_PER_FRAME, MemoryManager},
    },
    uefi_mmap::{MEMORY_MAP, is_available},
};

const UEFI_PAGE_BYTES: u64 = 4096;

fn frame_start(val: u64) -> usize {
    ((val as usize) / BYTES_PER_FRAME).min(MemoryManager::FRAME_COUNT)
}

fn frame_end(val: u64) -> usize {
    ((val as usize).div_ceil(BYTES_PER_FRAME)).min(MemoryManager::FRAME_COUNT)
}

pub fn init() {
    let mut memory_manager = MemoryManager::ZEROED;
    memory_manager.range = 0..MemoryManager::FRAME_COUNT;

    let mut available_end = 0u64;
    let mut covered_end = 0u64;

    for desc in MEMORY_MAP.entries() {
        let Some(page_bytes) = desc.page_count.checked_mul(UEFI_PAGE_BYTES) else {
            continue;
        };
        let Some(phys_end) = desc.phys_start.checked_add(page_bytes) else {
            continue;
        };
        if covered_end < desc.phys_start {
            memory_manager.mark_allocated(
                frame_start(covered_end),
                frame_end(desc.phys_start).saturating_sub(frame_start(covered_end)),
            );
        }
        if is_available(desc.ty) {
            available_end = available_end.max(phys_end);
        } else {
            memory_manager.mark_allocated(
                frame_start(desc.phys_start),
                frame_end(phys_end).saturating_sub(frame_start(desc.phys_start)),
            );
        }
        covered_end = covered_end.max(phys_end);
    }
    memory_manager.range = 1..frame_end(available_end);

    *MEMORY_MANAGER.lock() = memory_manager;
}
