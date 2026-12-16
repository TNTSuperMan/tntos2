use crate::interrupt::frame::InterruptFrame;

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
static mut EXCEPTION_HANDLERS: [*const (); 32] = [
    handle_without_code::<0> as _,  // #DE
    handle_without_code::<1> as _,  // #DB
    handle_without_code::<2> as _,  // nmi
    handle_without_code::<3> as _,  // #BP
    handle_without_code::<4> as _,  // #OF
    handle_without_code::<5> as _,  // #BR
    handle_without_code::<6> as _,  // #UD
    handle_without_code::<7> as _,  // #NM
    handle_with_code::<8> as _,     // #DF
    handle_without_code::<9> as _,  // coprocessor segment overrun (deprecated)
    handle_with_code::<10> as _,    // #TS
    handle_with_code::<11> as _,    // #NP
    handle_with_code::<12> as _,    // #SS
    handle_with_code::<13> as _,    // #GP
    handle_with_code::<14> as _,    // #PF
    handle_without_code::<15> as _, // reserved
    handle_without_code::<16> as _, // #MF
    handle_with_code::<17> as _,    // #AC
    handle_without_code::<18> as _, // #MC
    handle_without_code::<19> as _, // #XM/#XF
    handle_without_code::<20> as _, // #VE
    handle_with_code::<21> as _,    // #CP
    handle_without_code::<22> as _, // reserved
    handle_without_code::<23> as _, // reserved
    handle_without_code::<24> as _, // reserved
    handle_without_code::<25> as _, // reserved
    handle_without_code::<26> as _, // reserved
    handle_without_code::<27> as _, // reserved
    handle_without_code::<28> as _, // #HV
    handle_with_code::<29> as _,    // #VC
    handle_with_code::<30> as _,    // #SX
    handle_without_code::<31> as _, // reserved
];

pub fn get_exception_handlers() -> &'static [u64; 32] {
    const { assert!(size_of::<*const ()>() == size_of::<u64>()) }
    unsafe {
        // SAFETY
        // * x64ターゲットにおいて`*const ()`とu64のレイアウトは同じ
        // * 可変参照は作りません、この変数は内部可変性を持つこともありません
        (&raw const EXCEPTION_HANDLERS)
            .cast::<[u64; 32]>()
            .as_ref_unchecked()
    }
}

extern "x86-interrupt" fn handle_with_code<const VEC: u8>(frame: InterruptFrame, code: u64) {
    on_interrupt(VEC, frame, Some(code))
}

extern "x86-interrupt" fn handle_without_code<const VEC: u8>(frame: InterruptFrame) {
    on_interrupt(VEC, frame, None);
}

fn on_interrupt(vector: u8, frame: InterruptFrame, code: Option<u64>) {
    let exception: Option<Exception> = (vector, code).try_into().ok();
    match exception {
        Some(Exception::PageFault(code)) => {
            let cr2 = unsafe {
                let mut val = 0u64;
                core::arch::asm!("mov rax, cr2", out("rax") val);
                val
            };
            panic!("page fault, code: {code:03b}, at {cr2:#018X}\n{frame:?}")
        }
        Some(exception) => panic!("fault occurred, {exception} {frame:?}"),
        None => panic!("fault occurred, [unknown vec: {vector}, code: {code:?}] {frame:?}"),
    }
}
