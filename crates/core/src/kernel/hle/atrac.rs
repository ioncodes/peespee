use crate::{Address, Psp};

const SCE_ATRAC_ERROR_UNKNOWN_FORMAT: u32 = 0x80630006;

pub fn set_data_and_get_id(_psp: &mut Psp, _buffer: Address, _size: u32) -> u32 {
    tracing::error!("ATRAC data refused");
    SCE_ATRAC_ERROR_UNKNOWN_FORMAT
}
