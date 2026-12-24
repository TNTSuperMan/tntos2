use crate::acpi::fadt::Fadt;

#[repr(C, packed)]
pub struct DescriptionHeader {
    pub signature: [u8; 4],
    pub len: u32,
    pub revision: u8,
    pub checksum: u8,
    pub oem_id: [u8; 6],
    pub oem_table_id: [u8; 8],
    pub oem_revision: u32,
    pub creator_id: u32,
    pub creator_revision: u32,
}
impl DescriptionHeader {
    pub fn validate(&self, signature: &[u8]) -> Result<(), &'static str> {
        if self.signature != signature {
            return Err("invalid signature");
        }
        // TODO: チェックサム
        Ok(())
    }
    pub fn try_into_fadt(&self) -> Option<&'static Fadt> {
        if self.validate(b"FACP").is_ok() {
            unsafe { core::ptr::from_ref(self).cast::<Fadt>().as_ref() }
        } else {
            None
        }
    }
}
