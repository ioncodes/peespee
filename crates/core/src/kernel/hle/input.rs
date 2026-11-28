use crate::{Address, Memory, Psp};

pub fn read_buffer_positive(psp: &mut Psp, data: Address, _count: u32) -> u32 {
    psp.mmio.write32(data + 0, 0); // TODO: Timestamp?
    psp.mmio.write32(data + 4, psp.input.buttons.raw());
    psp.mmio.write8(data + 8, psp.input.lx);
    psp.mmio.write8(data + 9, psp.input.ly);
    psp.mmio.write8(data + 10, psp.input.rx);
    psp.mmio.write8(data + 11, psp.input.ry);
    1
}
