use crate::{Address, Memory, Psp};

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
