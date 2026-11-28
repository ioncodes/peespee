#[derive(Clone)]
pub struct Fpu {
    pub(super) fprs: [u32; 32], // lol document calls it fgr for General
    pub(super) fcrs: [Fcr; 32], // 1-30 is reserved
}

impl Fpu {
    pub fn new() -> Self {
        Self {
            fprs: [0; 32],
            fcrs: [Fcr::zeroed(); 32],
        }
    }

    pub fn condition(&self) -> bool {
        self.fcrs[31].condition()
    }

    pub fn set_condition(&mut self, value: bool) {
        self.fcrs[31].set_condition(value);
    }
}

#[chapa::bitfield(u32, order = lsb0)]
pub struct Fcr {
    #[bits(23)]
    condition: bool,
}
