use crate::ge::render::DisplayFramebuffer;
use crate::kernel::Syscall;
use crate::{Address, Memory};

impl<M: Memory> Syscall<'_, M> {
    pub fn set_display_mode(&mut self) {
        tracing::info!(
            mode = self.arg(0),
            width = self.arg(1),
            height = self.arg(2),
            "display mode set"
        );
        self.set_result(0);
    }

    pub fn set_frame_buffer(&mut self) {
        self.display.framebuffer = DisplayFramebuffer {
            address: Address(self.arg(0)).physical(),
            stride: self.arg(1),
        };
        tracing::trace!(
            %self.display.framebuffer.address,
            self.display.framebuffer.stride,
            "frame buffer set"
        );
        self.set_result(0);
    }

    pub fn wait_for_vblank(&mut self) {
        self.kernel.vblank_wait = true;
        self.set_result(0);
    }
}
