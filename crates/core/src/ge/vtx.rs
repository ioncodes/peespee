use crate::{Address, Memory};

pub struct VertexCursor<'a, M> {
    memory: &'a M,
    address: Address,
    max_align: u32,
}

impl<'a, M: Memory> VertexCursor<'a, M> {
    pub fn new(memory: &'a M, address: Address) -> Self {
        Self {
            memory,
            address,
            max_align: 1,
        }
    }

    pub fn read16(&mut self) -> u16 {
        self.address = self.address.align_up(2);
        let value = self.memory.read16(self.address);
        self.address += 2;
        self.max_align = self.max_align.max(2);
        value
    }

    pub fn read32(&mut self) -> u32 {
        self.address = self.address.align_up(4);
        let value = self.memory.read32(self.address);
        self.address += 4;
        self.max_align = self.max_align.max(4);
        value
    }

    pub fn finish(self) -> Address {
        self.address.align_up(self.max_align)
    }
}
