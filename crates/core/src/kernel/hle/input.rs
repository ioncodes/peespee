use crate::Memory;
use crate::kernel::Syscall;

impl<M: Memory> Syscall<'_, M> {
    pub fn read_buffer_positive(&mut self) {
        let addr = self.arg(0);
        // TODO: let count = self.arg(1);

        self.mmio.write32(addr + 0, 0); // TODO: Timestamp?
        self.mmio.write32(addr + 4, self.input.buttons.raw());
        self.mmio.write8(addr + 8, self.input.lx);
        self.mmio.write8(addr + 9, self.input.ly);
        self.mmio.write8(addr + 10, self.input.rx);
        self.mmio.write8(addr + 11, self.input.ry);

        self.set_result(1);
    }
}
