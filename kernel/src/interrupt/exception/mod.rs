mod handler;
pub use handler::get_exception_handlers;

// https://wiki.osdev.org/Exceptions

#[allow(clippy::enum_variant_names)] // OSDev Wikiでの名前をパクってるので
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Exception {
    DivisionError,
    Debug,
    NonMaskableInterrupt,
    Breakpoint,
    Overflow,
    BoundRangeExceeded,
    InvalidOpcode,
    DeviceNotAvailable,
    DoubleFault(u64),

    InvalidTts(u64),
    SegmentNotPresent(u64),
    StackSegmentFault(u64),
    GeneralProtectionFault(u64),
    PageFault(u64),

    X87FloatingPointException,
    AlignmentCheck(u64),
    MachineCheck,
    SimdFloatingPointException,
    VirtualizationException,
    ControlProectionException(u64),

    HypervisorInjectionException,
    VmmCommunicationException(u64),
    SecurityException(u64),
}
impl TryFrom<(u8, Option<u64>)> for Exception {
    type Error = (u8, Option<u64>);
    fn try_from(value: (u8, Option<u64>)) -> Result<Self, Self::Error> {
        use Exception::*;
        Ok(match value {
            (0, None) => DivisionError,
            (1, None) => Debug,
            (2, None) => NonMaskableInterrupt,
            (3, None) => Breakpoint,
            (4, None) => Overflow,
            (5, None) => BoundRangeExceeded,
            (6, None) => InvalidOpcode,
            (7, None) => DeviceNotAvailable,
            (8, Some(code)) => DoubleFault(code),

            (10, Some(code)) => InvalidTts(code),
            (11, Some(code)) => SegmentNotPresent(code),
            (12, Some(code)) => StackSegmentFault(code),
            (13, Some(code)) => GeneralProtectionFault(code),
            (14, Some(code)) => PageFault(code),

            (16, None) => X87FloatingPointException,
            (17, Some(code)) => AlignmentCheck(code),
            (18, None) => MachineCheck,
            (19, None) => SimdFloatingPointException,
            (20, None) => VirtualizationException,
            (21, Some(code)) => ControlProectionException(code),

            (28, None) => HypervisorInjectionException,
            (29, Some(code)) => VmmCommunicationException(code),
            (30, Some(code)) => SecurityException(code),

            _ => return Err(value),
        })
    }
}
impl core::fmt::Display for Exception {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        use Exception::*;
        match self {
            DivisionError => write!(f, "#DE"),
            Debug => write!(f, "#DB"),
            NonMaskableInterrupt => write!(f, "nmi"),
            Breakpoint => write!(f, "#BP"),
            Overflow => write!(f, "#OF"),
            BoundRangeExceeded => write!(f, "#BR"),
            InvalidOpcode => write!(f, "#UD"),
            DeviceNotAvailable => write!(f, "#NM"),
            DoubleFault(code) => write!(f, "#DF {code:#018x}"),

            InvalidTts(code) => write!(f, "#TS {code:#018x}"),
            SegmentNotPresent(code) => write!(f, "#NP {code:#018x}"),
            StackSegmentFault(code) => write!(f, "#SS {code:#018x}"),
            GeneralProtectionFault(code) => write!(f, "#GP {code:#018x}"),
            PageFault(code) => write!(f, "#PF {code:#018x}"),

            X87FloatingPointException => write!(f, "#MF"),
            AlignmentCheck(code) => write!(f, "#AC {code:#018x}"),
            MachineCheck => write!(f, "#MC"),
            SimdFloatingPointException => write!(f, "#XM"),
            VirtualizationException => write!(f, "#VE"),
            ControlProectionException(code) => write!(f, "#CP {code:#018x}"),

            HypervisorInjectionException => write!(f, "#HV"),
            VmmCommunicationException(code) => write!(f, "#VC {code:#018x}"),
            SecurityException(code) => write!(f, "#SEX {code:#018x}"),
        }
    }
}
