use crate::{Address, Psp};

const PRIMARY_INTR_VSYNC: u32 = 30;
const SECONDARY_INTR_VBLANK_START: u32 = 0;

pub fn register_interrupt_handler(
    psp: &mut Psp,
    intr_code: u32,
    subintr_code: u32,
    handler: Address,
    arg: u32,
) -> u32 {
    if let Some(source) = InterruptSource::from_codes(intr_code, subintr_code) {
        psp.kernel.register_interrupt_handler(source, handler, arg);
    }
    0
}

pub fn enable_interrupt(psp: &mut Psp, intr_code: u32, subintr_code: u32) -> u32 {
    if let Some(source) = InterruptSource::from_codes(intr_code, subintr_code) {
        psp.kernel.enable_interrupt(source);
    }
    0
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum InterruptSource {
    VblankStart,
}

impl InterruptSource {
    fn from_codes(intr_code: u32, subintr_code: u32) -> Option<Self> {
        match (intr_code, subintr_code) {
            (PRIMARY_INTR_VSYNC, SECONDARY_INTR_VBLANK_START) => Some(Self::VblankStart),
            _ => {
                tracing::error!(intr_code, subintr_code, "unknown interrupt");
                None
            }
        }
    }

    pub(crate) fn sub_code(self) -> u32 {
        match self {
            Self::VblankStart => SECONDARY_INTR_VBLANK_START,
        }
    }
}
