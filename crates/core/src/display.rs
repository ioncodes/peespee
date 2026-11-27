use crate::Address;
use crate::ge::render::DisplayFramebuffer;

pub const DISPLAY_WIDTH: u32 = 480;
pub const DISPLAY_HEIGHT: u32 = 272;

pub struct Display {
    pub(crate) framebuffer: DisplayFramebuffer,
}

impl Display {
    pub fn new() -> Self {
        Self {
            framebuffer: DisplayFramebuffer {
                address: Address::NULL,
                stride: 512,
            },
        }
    }
}
