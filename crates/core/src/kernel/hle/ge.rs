use crate::kernel::{GeCallback, Interrupt, Syscall};
use crate::mmio::VRAM_ADDR;
use crate::{Address, Memory};

impl<M: Memory> Syscall<'_, M> {
    pub fn get_edram_addr(&mut self) {
        self.set_result(VRAM_ADDR);
    }

    pub fn enqueue_display_list(&mut self) {
        let callback_id = Some(self.arg(2)).filter(|&id| (id as i32) >= 0);
        let id = self
            .ge
            .queue_display_list(self.mmio, self.arg(0), self.arg(1), callback_id);
        self.set_result(id);
        self.raise_finish_interrupts();
    }

    pub fn set_ge_callback(&mut self) {
        let param = self.arg(0);
        let finish = self.mmio.read32(param + 8);
        let finish_cookie = self.mmio.read32(param + 12);

        debug_assert!(self.kernel.ge_callbacks.len() < 16);
        self.kernel.ge_callbacks.push(GeCallback {
            finish: finish.into(),
            finish_cookie,
        });
        self.set_result(self.kernel.ge_callbacks.len() as u32 - 1);
    }

    pub fn update_stall_address(&mut self) {
        let handle = self.arg(0);
        let stall_address = self.arg(1);
        self.ge
            .update_stall_address(self.mmio, handle, stall_address);
        self.raise_finish_interrupts();
    }

    fn raise_finish_interrupts(&mut self) {
        while let Some(finish) = self.ge.next_finish() {
            let callback = &self.kernel.ge_callbacks[finish.callback_id as usize];
            if callback.finish != Address::NULL {
                self.kernel.interrupts.push_back(Interrupt {
                    entry: callback.finish,
                    arguments: [
                        finish.label as u16 as u32,
                        callback.finish_cookie,
                        finish.address.into(),
                    ],
                });
            }
        }
    }
}
