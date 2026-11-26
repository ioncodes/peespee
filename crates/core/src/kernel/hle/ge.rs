use crate::{Memory, kernel::Syscall, mmio::VRAM_ADDR};

impl<M: Memory> Syscall<'_, M> {
    pub fn get_edram_addr(&mut self) {
        self.set_result(VRAM_ADDR);
    }

    pub fn enqueue_display_list(&mut self) {
        let id = self
            .ge
            .queue_display_list(self.mmio, self.arg(0), self.arg(1));
        self.set_result(id);
    }

    pub fn update_stall_address(&mut self) {
        let handle = self.arg(0);
        let stall_address = self.arg(1);
        self.ge
            .update_stall_address(self.mmio, handle, stall_address);
    }
}
