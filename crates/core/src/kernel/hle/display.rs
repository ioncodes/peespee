use crate::ge::render::DisplayFramebuffer;
use crate::kernel::threads::WaitType;
use crate::{Address, Psp};

pub fn set_display_mode(_psp: &mut Psp, mode: u32, width: u32, height: u32) -> u32 {
    tracing::info!(mode, width, height, "display mode set");
    0
}

pub fn set_frame_buffer(psp: &mut Psp, address: Address, stride: u32) -> u32 {
    psp.display.framebuffer = DisplayFramebuffer {
        address: address.physical(),
        stride,
    };
    tracing::trace!(
        %psp.display.framebuffer.address,
        psp.display.framebuffer.stride,
        "frame buffer set"
    );
    0
}

pub fn wait_for_vblank(psp: &mut Psp) -> u32 {
    psp.kernel.threads.wait_current(WaitType::Vblank);
    0
}

pub fn wait_for_vblank_callback(psp: &mut Psp) -> u32 {
    self::wait_for_vblank(psp)
}

pub fn get_vcount(psp: &mut Psp) -> u32 {
    psp.display.vcount
}
