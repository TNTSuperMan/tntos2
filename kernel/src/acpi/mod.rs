use crate::utils::once::Once;

static RSDP: Once<RsdpSendSync> = Once::new();
struct RsdpSendSync(shared::Rsdp);
unsafe impl Send for RsdpSendSync {}
unsafe impl Sync for RsdpSendSync {}

fn validate(rsdp: &shared::Rsdp) -> Result<(), &'static str> {
    if &rsdp.signature != b"RSD PTR " {
        return Err("invalid signature");
    }
    if rsdp.revision != 2 {
        return Err("ACPI revision must be 2");
    }
    let bin = unsafe {
        // SAFETY: shared::RsdpはUnsafeCellを持ちません
        core::slice::from_raw_parts(
            core::ptr::from_ref(rsdp).cast::<u8>(),
            size_of::<shared::Rsdp>(),
        )
    };
    let sum1: u8 = bin[..20].iter().sum();
    if sum1 != 0 {
        return Err("sum of 20 bytes must be 0");
    }
    let sum2: u8 = bin[..36].iter().sum();
    if sum2 != 0 {
        return Err("sum of 36 bytes must be 0");
    }

    Ok(())
}

pub fn init_rsdp(rsdp: *const shared::Rsdp) {
    Once::init(&RSDP, RsdpSendSync(unsafe { rsdp.read() }));
}
