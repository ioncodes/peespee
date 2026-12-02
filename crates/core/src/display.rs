use std::time::Duration;

use crate::Address;
use crate::ge::render::DisplayFramebuffer;

pub const DISPLAY_WIDTH: u32 = 480;
pub const DISPLAY_HEIGHT: u32 = 272;
pub const FRAME_DURATION: Duration = Duration::from_nanos(1_001_000_000 / 60);

pub struct Display {
    pub(crate) framebuffer: DisplayFramebuffer,
    pub(crate) vcount: u32,
}

impl Display {
    pub fn new() -> Self {
        Self {
            framebuffer: DisplayFramebuffer {
                address: Address(0x0400_0000),
                stride: 512,
            },
            vcount: 0,
        }
    }
}
