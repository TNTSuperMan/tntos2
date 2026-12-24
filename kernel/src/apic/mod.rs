use core::ptr::without_provenance_mut;

pub const LAPIC_TIMER_INTVEC: u8 = 0x41;

const LVT_TIMER: *mut u32 = without_provenance_mut(0xFEE0_0320);
const INITIAL_COUNT: *mut u32 = without_provenance_mut(0xFEE0_0380);
const CURRENT_COUNT: *mut u32 = without_provenance_mut(0xFEE0_0390);
const DIVICE_CONFIG: *mut u32 = without_provenance_mut(0xFEE0_03E0);

pub fn init() {
    unsafe {
        DIVICE_CONFIG.write_volatile(0b1011); // 1:1
        LVT_TIMER.write_volatile(0b010 << 16 | LAPIC_TIMER_INTVEC as u32); // not-masked, periodic
        INITIAL_COUNT.write_volatile(u32::MAX);
    }
}
