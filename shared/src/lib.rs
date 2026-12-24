#![no_std]

pub type KernelEntryPoint = extern "sysv64" fn(&KernelEntrypointOptions) -> !;

#[repr(C)]
#[derive(Clone)]
pub struct KernelEntrypointOptions {
    pub frame_buffer: FrameBufferOptions,
    pub memory_map: MemoryMap,

    pub image: uefi::Handle,
    pub table: core::ptr::NonNull<uefi_raw::table::system::SystemTable>,
    pub rsdp: *const Rsdp,
}
impl core::fmt::Debug for KernelEntrypointOptions {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "KEntryOpt
frame: #{:>016X} {}x{}
image: #{:>016X}
table: #{:>016X}",
            self.frame_buffer.frame_buffer.addr(),
            self.frame_buffer.horizontal_resolution,
            self.frame_buffer.vertical_resolution,
            self.image.as_ptr().addr(),
            self.table.addr(),
        )
    }
}

#[derive(Clone)]
#[repr(C)]
pub struct FrameBufferOptions {
    pub frame_buffer: *mut u8,
    pub horizontal_resolution: u32,
    pub vertical_resolution: u32,
    pub pixels_per_scanline: u32,
    pub pixel_format: PixelFormat,
}

#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub enum PixelFormat {
    Rgb,
    Bgr,
}

#[repr(C)]
#[derive(Clone)]
pub struct MemoryMap {
    pub buffer: Slice<'static, u8>,

    pub map_size: usize,
    pub desc_size: usize,
    pub map_key: uefi::mem::memory_map::MemoryMapKey,
    pub desc_version: u32,
}

#[repr(C)]
#[derive(Clone)]
pub struct Slice<'a, T> {
    ptr: *const T,
    len: usize,
    _slice: core::marker::PhantomData<&'a [T]>,
}
impl<'a, T> Slice<'a, T> {
    pub fn new(slice: &'a [T]) -> Self {
        Self {
            ptr: slice.as_ptr(),
            len: slice.len(),
            _slice: core::marker::PhantomData,
        }
    }
    pub fn as_slice(&self) -> &'a [T] {
        unsafe {
            // SAFETY:　この構造体の値を構築するのはSlice::newのみ
            // Slice::newは有効なスライスのポインタ・長さで構築するため安全
            core::slice::from_raw_parts(self.ptr, self.len)
        }
    }
}

#[repr(C, packed)]
pub struct Rsdp {
    pub signature: [u8; 8],
    pub checksum: u8,
    pub oem_id: [u8; 6],
    pub revision: u8,
    pub rsdt_addr: u32,
    pub len: u32,
    pub xsdt_addr: u64,
    pub extended_checksum: u8,
    pub reserved: [u8; 3],
}
