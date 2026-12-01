use crate::{Address, Memory, Psp};

pub fn memcpy(psp: &mut Psp, dst: Address, src: Address, size: u32) -> u32 {
    psp.mmio.copy(dst, src, size as usize);
    0
}
