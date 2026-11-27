use core::display::{DISPLAY_HEIGHT, DISPLAY_WIDTH};
use core::ge::render::{DisplayFramebuffer, RenderCommand, Renderer};
use core::{Memory, Mmio};

pub struct SoftwareRenderer {
    frame: Vec<u8>,
}

impl SoftwareRenderer {
    pub fn new() -> Self {
        Self {
            frame: vec![0; (DISPLAY_WIDTH * DISPLAY_HEIGHT * 4) as usize],
        }
    }

    pub fn frame(&self) -> &[u8] {
        &self.frame
    }
}

impl Renderer for SoftwareRenderer {
    fn submit(&mut self, _memory: &Mmio, commands: &[RenderCommand]) {
        for command in commands {
            let RenderCommand::Draw(draw) = command;
            todo!("{:?}", draw.primitive);
        }
    }

    fn present(&mut self, memory: &Mmio, framebuffer: &DisplayFramebuffer) {
        let row_size = (DISPLAY_WIDTH * 4) as usize;
        for (y, row) in self.frame.chunks_exact_mut(row_size).enumerate() {
            let source = y * (framebuffer.stride * 4) as usize;
            memory.read(framebuffer.address.wrapping_add(source), row);
        }
    }
}
