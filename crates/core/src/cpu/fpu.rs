#[derive(Clone)]
pub struct Fpu {
    pub(super) fprs: [u32; 32], // lol document calls it fgr for General
    pub(super) fcrs: [u32; 32], // 1-30 is reserved
}

impl Fpu {
    pub fn new() -> Self {
        Self {
            fprs: [0; 32],
            fcrs: [0; 32],
        }
    }
}
