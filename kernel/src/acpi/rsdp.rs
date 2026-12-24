use crate::{acpi::xsdt::XsdtRef, utils::once::Once};

pub static RSDP: Once<RsdpSendSync> = Once::new();
pub struct RsdpSendSync(shared::Rsdp);
unsafe impl Send for RsdpSendSync {}
unsafe impl Sync for RsdpSendSync {}
impl core::ops::Deref for RsdpSendSync {
    type Target = shared::Rsdp;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
impl RsdpSendSync {
    pub fn validate(&self) -> Result<(), &'static str> {
        if &self.signature != b"RSD PTR " {
            return Err("invalid signature");
        }
        if self.revision != 2 {
            return Err("ACPI revision must be 2");
        }
        let bin = unsafe {
            // SAFETY: shared::RsdpはUnsafeCellを持ちません
            core::slice::from_raw_parts(
                core::ptr::from_ref(&self.0).cast::<u8>(),
                size_of::<shared::Rsdp>(),
            )
        };
        let sum1 = bin[..20].iter().fold(0u8, |a, b| a.wrapping_add(*b));
        if sum1 != 0 {
            return Err("sum of 20 bytes must be 0");
        }
        let sum2: u8 = bin[..36].iter().fold(0u8, |a, b| a.wrapping_add(*b));
        if sum2 != 0 {
            return Err("sum of 36 bytes must be 0");
        }

        Ok(())
    }
    pub fn xsdt(&self) -> XsdtRef {
        XsdtRef {
            header: core::ptr::with_exposed_provenance(self.0.xsdt_addr as usize),
        }
    }
}

pub fn init_rsdp(rsdp: *const shared::Rsdp) {
    Once::init(&RSDP, RsdpSendSync(unsafe { rsdp.read() }));
}
