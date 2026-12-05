use crate::Psp;

pub fn activate(_psp: &mut Psp, _mode: u32, _alias: String) -> u32 {
    0
}

pub fn drive_status(_psp: &mut Psp) -> u32 {
    0x22 // SCE_UMD_READABLE | SCE_UMD_READY
}

pub fn wait_drive_status(_psp: &mut Psp, state: u32, timeout: u32) -> u32 {
    tracing::error!(
        state = format_args!("{:08X}", state),
        timeout,
        "wait_drive_status called"
    );
    0
}

pub fn wait_drive_status_callback(psp: &mut Psp, state: u32, timeout: u32) -> u32 {
    self::wait_drive_status(psp, state, timeout)
}

pub fn check_medium(_psp: &mut Psp) -> u32 {
    1 // disc present
}
