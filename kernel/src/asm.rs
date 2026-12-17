pub fn stop() -> ! {
    loop {
        unsafe {
            core::arch::asm!("hlt");
        }
    }
}

pub fn io_out(addr: u16, data: u32) {
    unsafe {
        core::arch::asm!(
            "out dx, eax",
            in("dx") addr,
            in("eax") data,
        );
    }
}

pub fn io_in(addr: u16) -> u32 {
    let mut data = 0;
    unsafe {
        core::arch::asm!(
            "in eax, dx",
            in("dx") addr,
            out("eax") data,
        );
    }
    data
}

/*
pub fn get_cs() -> u16 {
    let mut data: u16 = 0;
    unsafe {
        core::arch::asm!(
            "mov ax, cs",
            out("ax") data,
        );
    }
    data
}
*/

pub fn set_ds_all(value: u16) {
    unsafe {
        core::arch::asm!(
            "mov ds, di
            mov es, di
            mov fs, di
            mov gs, di",
            in("di") value,
        );
    }
}

pub fn set_csss(cs: u16, ss: u16) {
    let cs_64 = cs as u64;
    unsafe {
        core::arch::asm!(
            "mov ss, si
            lea rax, [rip + 2f]
            push rdi
            push rax
            retfq
            2:
            ",
            in("rdi") cs_64,
            in("si") ss,
            out("rax") _,
        )
    }
}

pub fn get_cr3() -> u64 {
    let mut value = 0;
    unsafe {
        core::arch::asm!(
            "mov {}, cr3",
            out(reg) value,
        );
    }
    value
}
pub fn set_cr3(value: u64) {
    unsafe {
        core::arch::asm!(
            "mov cr3, {}",
            in(reg) value,
        );
    }
}

pub fn enable_int() {
    unsafe { core::arch::asm!("sti") }
}
pub fn disable_int() {
    unsafe { core::arch::asm!("cli") }
}
