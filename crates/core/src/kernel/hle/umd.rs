use crate::Psp;

pub fn activate(_psp: &mut Psp, _mode: u32, _alias: String) -> u32 {
    0
}

pub fn drive_status(_psp: &mut Psp) -> u32 {
    0x22 // SCE_UMD_READABLE | SCE_UMD_READY
}

pub fn check_medium(_psp: &mut Psp) -> u32 {
    1 // disc present
}
