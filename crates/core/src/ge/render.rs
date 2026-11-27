pub use super::cmd::{ColorFormat, Primitive};
use crate::ge::cmd::{TexturePixelFormat, TextureStorageMode};
use crate::{Address, Mmio};

pub trait Renderer {
    fn submit(&mut self, memory: &Mmio, commands: &[RenderCommand]);
    fn present(&mut self, memory: &Mmio, framebuffer: &DisplayFramebuffer);
}

pub enum RenderCommand {
    Draw(Draw),
}

pub struct Draw {
    pub primitive: Primitive,
    pub vertices: Vec<Vertex>,
    pub state: RenderState,
}

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Vertex {
    pub position: [f32; 3],
    pub color: [u8; 4],
    pub uv: [u16; 2],
}

pub struct TextureState {
    pub address: Address,
    pub width: u32,
    pub height: u32,
    pub stride: u32,
    pub format: TexturePixelFormat,
    pub mode: TextureStorageMode,
    pub clut: Option<ClutState>,
}

pub struct ClutState {
    pub data: Vec<u8>,
    pub format: ColorFormat,
    pub shift: u8,
    pub mask: u8,
    pub offset: u8,
}

pub struct RenderState {
    pub texture: Option<TextureState>,

    pub framebuffer_address: Address,
    pub framebuffer_width: u32,
    pub framebuffer_format: ColorFormat,
}

pub struct DisplayFramebuffer {
    pub address: Address,
    pub stride: u32,
}
