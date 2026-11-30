use uefi::{
    boot::MemoryType,
    mem::memory_map::{MemoryMapMeta, MemoryMapRef},
};

use crate::utils::sync::Once;

pub static MEMORY_MAP: Once<MemoryMapRef<'static>> = Once::new();

pub fn init(memmap: shared::MemoryMap) {
    let memmap = MemoryMapRef::new(
        memmap.buffer.as_slice(),
        MemoryMapMeta {
            map_size: memmap.map_size,
            desc_size: memmap.desc_size,
            map_key: memmap.map_key,
            desc_version: memmap.desc_version,
        },
    )
    .expect("corrupt memorymap received from loader");
    Once::try_init(&MEMORY_MAP, memmap).expect("memmap already initialized");
}

pub fn is_available(typ: MemoryType) -> bool {
    match typ {
        MemoryType::BOOT_SERVICES_CODE
        | MemoryType::BOOT_SERVICES_DATA
        | MemoryType::CONVENTIONAL => true,
        _ => false,
    }
}
