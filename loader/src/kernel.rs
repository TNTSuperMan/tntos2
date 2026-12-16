use crate::file::FileBuffer;
use core::ops::Range;
use uefi::{
    boot::{self, AllocateType, MemoryType},
    proto::media::file::{Directory, File, FileAttribute, FileMode},
};

struct Elf64Ehdr<'a> {
    slice: &'a [u8],
}
#[allow(unused)]
impl<'a> Elf64Ehdr<'a> {
    fn half(&self, start: usize) -> u16 {
        u16::from_le_bytes(self.slice[start..(start + 2)].try_into().unwrap())
    }
    fn word(&self, start: usize) -> u32 {
        u32::from_le_bytes(self.slice[start..(start + 4)].try_into().unwrap())
    }
    fn off(&self, start: usize) -> u64 {
        u64::from_le_bytes(self.slice[start..(start + 8)].try_into().unwrap())
    }

    pub fn ident(&self) -> [u8; 16] {
        self.slice[0..16].try_into().unwrap()
    }
    pub fn typ(&self) -> u16 {
        self.half(16)
    }
    pub fn machine(&self) -> u16 {
        self.half(18)
    }
    pub fn version(&self) -> u32 {
        self.word(20)
    }
    pub fn entry(&self) -> u64 {
        self.off(24)
    }
    pub fn phoff(&self) -> u64 {
        self.off(32)
    }
    pub fn shoff(&self) -> u64 {
        self.off(40)
    }
    pub fn flags(&self) -> u32 {
        self.word(48)
    }
    pub fn ehsize(&self) -> u16 {
        self.half(52)
    }
    pub fn phentsize(&self) -> u16 {
        self.half(54)
    }
    pub fn phnum(&self) -> u16 {
        self.half(56)
    }
    pub fn shentsize(&self) -> u16 {
        self.half(58)
    }
    pub fn shnum(&self) -> u16 {
        self.half(60)
    }
    pub fn shstrndx(&self) -> u16 {
        self.half(62)
    }

    pub fn phdrs(&self) -> PhdrIter<'a, '_> {
        PhdrIter {
            ehdr: self,
            count: 0,
        }
    }
}

struct PhdrIter<'a, 'b> {
    ehdr: &'b Elf64Ehdr<'a>,
    count: usize,
}
impl<'a, 'b> Iterator for PhdrIter<'a, 'b> {
    type Item = Elf64Phdr<'a>;
    fn next(&mut self) -> Option<Self::Item> {
        if self.count >= self.ehdr.phnum() as usize {
            None
        } else {
            let range = (self.ehdr.phoff() as usize + self.count * Elf64Phdr::SIZE)
                ..(self.ehdr.phoff() as usize + (self.count + 1) * Elf64Phdr::SIZE);
            self.count += 1;
            Some(Elf64Phdr {
                slice: &self.ehdr.slice[range],
            })
        }
    }
}

struct Elf64Phdr<'a> {
    slice: &'a [u8],
}
#[allow(unused)]
impl<'a> Elf64Phdr<'a> {
    const SIZE: usize = 56;
    fn word(&self, start: usize) -> u32 {
        u32::from_le_bytes(self.slice[start..(start + 4)].try_into().unwrap())
    }
    fn off(&self, start: usize) -> u64 {
        u64::from_le_bytes(self.slice[start..(start + 8)].try_into().unwrap())
    }

    pub fn typ(&self) -> u32 {
        self.word(0)
    }
    pub fn flags(&self) -> u32 {
        self.word(4)
    }
    pub fn offset(&self) -> u64 {
        self.off(8)
    }
    pub fn vaddr(&self) -> u64 {
        self.off(16)
    }
    pub fn paddr(&self) -> u64 {
        self.off(24)
    }
    pub fn filesz(&self) -> u64 {
        self.off(32)
    }
    pub fn memsz(&self) -> u64 {
        self.off(40)
    }
    pub fn align(&self) -> u64 {
        self.off(48)
    }
}

fn calc_load_address_range(elf: &[u8]) -> Result<Range<u64>, &'static str> {
    if elf.len() < 64 {
        return Err("ELF header is truncated");
    }
    if &elf[0..4] != b"\x7fELF" || elf[4] != 2 || elf[5] != 1 {
        return Err("unsupported ELF format");
    }

    let ehdr = Elf64Ehdr { slice: elf };
    if ehdr.ehsize() as usize != 64 {
        return Err("invalid ELF header size");
    }
    if ehdr.phentsize() as usize != Elf64Phdr::SIZE {
        return Err("invalid ELF program header size");
    }
    let phoff = ehdr.phoff() as usize;
    let phnum = ehdr.phnum() as usize;
    let table_end = phoff
        .checked_add(
            phnum
                .checked_mul(Elf64Phdr::SIZE)
                .ok_or("invalid ELF program header table")?,
        )
        .ok_or("invalid ELF program header table")?;
    if table_end > elf.len() {
        return Err("ELF program header table is truncated");
    }

    let mut range: Option<Range<u64>> = None;

    for phdr in ehdr.phdrs() {
        if phdr.typ() != 1
        /* PT_LAOD */
        {
            continue;
        }
        let file_end = (phdr.offset() as usize)
            .checked_add(phdr.filesz() as usize)
            .ok_or("invalid ELF segment range")?;
        if file_end > elf.len() {
            return Err("ELF segment is truncated");
        }
        if phdr.filesz() > phdr.memsz() {
            return Err("ELF segment file size exceeds memory size");
        }
        let segment_end = phdr
            .vaddr()
            .checked_add(phdr.memsz())
            .ok_or("invalid ELF segment range")?;
        range = Some(range.map_or(phdr.vaddr()..segment_end, |range| {
            range.start.min(phdr.vaddr())..range.end.max(segment_end)
        }));
    }

    range.ok_or("ELF has no loadable segment")
}

unsafe fn copy_load_segments(elf: &[u8]) -> Result<(), &'static str> {
    let ehdr = Elf64Ehdr { slice: elf };

    for phdr in ehdr.phdrs() {
        if phdr.typ() != 1
        /* PT_LOAD */
        {
            continue;
        }
        let source_end = (phdr.offset() as usize)
            .checked_add(phdr.filesz() as usize)
            .ok_or("invalid ELF segment range")?;
        if source_end > elf.len() {
            return Err("ELF segment is truncated");
        }
        if phdr.filesz() > phdr.memsz() {
            return Err("ELF segment file size exceeds memory size");
        }
        let destination_end = phdr
            .vaddr()
            .checked_add(phdr.memsz())
            .ok_or("invalid ELF segment range")?;
        if usize::try_from(destination_end).is_err() {
            return Err("invalid ELF segment address");
        }
        let source_offset =
            usize::try_from(phdr.offset()).map_err(|_| "invalid ELF segment offset")?;
        let file_size = usize::try_from(phdr.filesz()).map_err(|_| "invalid ELF segment size")?;
        let destination =
            usize::try_from(phdr.vaddr()).map_err(|_| "invalid ELF segment address")?;

        unsafe {
            core::ptr::copy_nonoverlapping(
                elf.as_ptr().add(source_offset),
                core::ptr::with_exposed_provenance_mut(destination),
                file_size,
            );
        }

        let remain_addr = destination
            .checked_add(file_size)
            .ok_or("invalid ELF segment range")?;
        let remain_bytes = usize::try_from(phdr.memsz() - phdr.filesz())
            .map_err(|_| "invalid ELF segment size")?;
        unsafe {
            core::ptr::write_bytes(
                core::ptr::with_exposed_provenance_mut::<u8>(remain_addr),
                0,
                remain_bytes,
            );
        }
    }
    Ok(())
}

pub fn load_kernel(rootdir: &mut Directory) -> Result<shared::KernelEntryPoint, &'static str> {
    let kernel_file = rootdir
        .open(
            uefi::CStr16::from_str_with_buf("\\kernel.elf", &mut [0; 12])
                .map_err(|_| "failed to load kernel path")?,
            FileMode::Read,
            FileAttribute::empty(),
        )
        .map_err(|_| "failed to open kernel")?;
    let kernel_data = FileBuffer::new(kernel_file)?;
    let kernel_slice = kernel_data.as_slice();

    let mut kernel_addr_range = calc_load_address_range(kernel_slice)?;
    kernel_addr_range.start &= !0xfff;
    kernel_addr_range.end = kernel_addr_range.end.div_ceil(0x1000) * 0x1000;
    let load_size = kernel_addr_range
        .end
        .checked_sub(kernel_addr_range.start)
        .ok_or("invalid ELF load range")?;
    let num_pages =
        usize::try_from(load_size.div_ceil(0x1000)).map_err(|_| "ELF load range is too large")?;

    let ehdr = Elf64Ehdr {
        slice: kernel_slice,
    };
    let entrypoint = ehdr.entry();
    if entrypoint < kernel_addr_range.start || entrypoint >= kernel_addr_range.end {
        return Err("ELF entry point is outside loadable segments");
    }
    let entrypoint =
        usize::try_from(entrypoint).map_err(|_| "ELF entry point is not addressable")?;

    log::debug!(
        "kernel file loaded. range: {:>016X} ~ {:>016X} ({num_pages} pages), entry: {entrypoint:>016X}",
        kernel_addr_range.start,
        kernel_addr_range.end
    );

    boot::allocate_pages(
        AllocateType::Address(kernel_addr_range.start),
        MemoryType::LOADER_DATA,
        num_pages,
    )
    .map_err(|_| "failed to alloc kernel page")?;

    unsafe { copy_load_segments(kernel_slice)? };

    Ok(unsafe {
        // usize → extern "sysv64" fnの変換はこれで合ってるはず
        core::mem::transmute::<usize, shared::KernelEntryPoint>(entrypoint)
    })
}
