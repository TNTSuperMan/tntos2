use crate::acpi::header::DescriptionHeader;
use core::ops::Deref;

pub struct XsdtRef {
    pub header: *const DescriptionHeader,
}
impl XsdtRef {
    pub fn validate(&self) -> Result<(), &'static str> {
        unsafe {
            self.header
                .as_ref()
                .ok_or("xsdt is nullptr")
                .and_then(|e| e.validate(b"XSDT"))
        }
    }
    pub fn get(&self, index: usize) -> &'static DescriptionHeader {
        unsafe {
            core::ptr::with_exposed_provenance::<DescriptionHeader>(usize::from_le_bytes(
                self[index],
            ))
            .as_ref()
            .expect("xsdt access nonnull")
        }
    }
}
impl Deref for XsdtRef {
    type Target = [[u8; 8]];
    /// FIXME: デンジャラス仕様となっています。勝手に参照`&'static DescriptionHeader`を錬成したりします
    fn deref(&self) -> &[[u8; 8]] {
        let len = (unsafe { self.header.read() }.len as usize - size_of::<DescriptionHeader>())
            / size_of::<[u8; 8]>();
        unsafe { core::slice::from_raw_parts(self.header.add(1).cast(), len) }
    }
}
