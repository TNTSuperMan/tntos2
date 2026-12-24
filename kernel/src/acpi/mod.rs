// ここらへんヤバいです

use crate::{
    acpi::{fadt::FADT, rsdp::RSDP},
    asm::io_in,
    utils::once::Once,
};

mod fadt;
mod header;
mod rsdp;
mod xsdt;

pub fn init(rsdp: *const shared::Rsdp) {
    rsdp::init_rsdp(rsdp);
    if let Err(msg) = RSDP.validate() {
        panic!("invalid rsdp: {msg}");
    }
    let xsdt = RSDP.xsdt();
    if let Err(msg) = xsdt.validate() {
        panic!("invalid xsdt: {msg}");
    }
    let Some(fadt) = (0..xsdt.len()).find_map(|i| xsdt.get(i).try_into_fadt()) else {
        panic!("fadt not found")
    };
    Once::init(&FADT, fadt);
}

const PM_TIMER_FREQ: f64 = 3579545.0;
pub fn busy_wait(duration: core::time::Duration) {
    let pm_timer_32 = (FADT.flags & 0b100000000) != 0;
    let start = io_in(FADT.pm_tmr_blk as u16);
    let mut end = start + (PM_TIMER_FREQ * duration.as_secs_f64()) as u32;
    if !pm_timer_32 {
        end &= 0x00FFFFFF;
    }
    if end < start {
        while io_in(FADT.pm_tmr_blk as u16) >= start {
            core::hint::spin_loop();
        }
    }
    while io_in(FADT.pm_tmr_blk as u16) < end {
        core::hint::spin_loop();
    }
}
