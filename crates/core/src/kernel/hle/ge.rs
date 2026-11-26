use crate::{Memory, kernel::Syscall, mmio::VRAM_ADDR};

impl<M: Memory> Syscall<'_, M> {
    pub fn get_edram_addr(&mut self) {
        self.set_result(VRAM_ADDR);
    }

    pub fn enqueue_display_list(&mut self) {
        let mut list = Vec::new();
        let mut idx = 0;
        loop {
            let val = self.mmio.read32(self.arg(0) + idx);
            list.push(val);
            if val >> 24 == 0x0C {
                break;
            }
            idx += 4;
        }
        self.ge.queue_display_list(list);
        self.set_result(0); // unique display list id
    }
}
