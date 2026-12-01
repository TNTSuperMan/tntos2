#[derive(Clone)]
#[repr(C)]
pub struct InterruptFrame {
    pub rip: u64,
    pub cs: u64,
    pub rflags: u64,
    pub rsp: u64,
    pub ss: u64,
}
impl core::fmt::Debug for InterruptFrame {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "Interrupt frame:
RIP: {:>016X} RSP: {:>016X}
 CS: {:>016X}  SS: {:>016X}
rfg: {:>016X}",
            self.rip, self.rsp, self.cs, self.ss, self.rflags
        )
    }
}
