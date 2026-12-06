use crate::{Address, Memory, Psp};

const SCE_MPEG_ERROR_PSMFPLAYER_NOT_SUPPORTED: u32 = 0x80616003;

pub fn create_ringbuffer(
    psp: &mut Psp,
    ringbuffer: Address,
    pack_count: u32,
    _buffer: Address,
    _size: u32,
    _callback: Address,
    _callback_data: Address,
) -> u32 {
    psp.mmio.write32(ringbuffer, pack_count);
    0
}

pub fn ringbuffer_available_size(psp: &mut Psp, ringbuffer: Address) -> u32 {
    psp.mmio.read32(ringbuffer)
}

pub fn create_psmf_player(_psp: &mut Psp) -> u32 {
    tracing::error!("PSMF player creation refused");
    SCE_MPEG_ERROR_PSMFPLAYER_NOT_SUPPORTED
}
