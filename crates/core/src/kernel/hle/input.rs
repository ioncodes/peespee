use crate::kernel::threads::WaitType;
use crate::{Address, Memory, Psp};

pub fn set_sampling_cycle(_psp: &mut Psp, cycle: u32) -> u32 {
    if cycle != 0 {
        tracing::error!(cycle, "unsupported controller sampling cycle");
    }

    0
}

pub fn read_buffer_positive(psp: &mut Psp, data: Address, _count: u32) -> u32 {
    if !std::mem::take(&mut psp.kernel.controller_sampled) {
        psp.kernel.threads.wait_current(WaitType::ControllerSample);
    }

    psp.mmio.write32(data + 0, 0); // TODO: Timestamp?
    psp.mmio.write32(data + 4, psp.input.buttons.raw());
    psp.mmio.write8(data + 8, psp.input.lx);
    psp.mmio.write8(data + 9, psp.input.ly);
    psp.mmio.write8(data + 10, psp.input.rx);
    psp.mmio.write8(data + 11, psp.input.ry);
    1
}

pub fn peek_buffer_positive(psp: &mut Psp, data: Address, _count: u32) -> u32 {
    psp.mmio.write32(data + 0, 0); // TODO: Timestamp?
    psp.mmio.write32(data + 4, psp.input.buttons.raw());
    psp.mmio.write8(data + 8, psp.input.lx);
    psp.mmio.write8(data + 9, psp.input.ly);
    psp.mmio.write8(data + 10, psp.input.rx);
    psp.mmio.write8(data + 11, psp.input.ry);
    1
}
