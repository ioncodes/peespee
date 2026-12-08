pub use super::cmd::{
    BlendEquation, BlendFactorA, BlendFactorB, ColorFormat, Primitive, StencilOperation,
    TestFunction, TextureColorComponents, TextureFunction, TexturePixelFormat, TextureStorageMode,
    WrapMode,
};
use crate::{Address, Mmio};

const CLUT_OFFSET_ENTRIES: usize = 16;

pub trait Renderer {
    fn submit(&mut self, memory: &Mmio, commands: &[RenderCommand]);
    fn present(&mut self, memory: &Mmio, framebuffer: &DisplayFramebuffer);
}

pub enum RenderCommand {
    Draw(Draw),
    FlushTextures,
}

pub struct Draw {
    pub primitive: Primitive,
    pub vertices: Vec<Vertex>,
    pub state: RenderState,
}

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Vertex {
    pub position: [f32; 4],
    pub color: [u8; 4],
    pub uv: [f32; 2],
}

pub struct TextureState {
    pub address: Address,
    pub width: u32,
    pub height: u32,
    pub stride: u32,
    pub format: TexturePixelFormat,
    pub mode: TextureStorageMode,
    pub clut: Option<ClutState>,
    pub func: TextureFunction,
    pub environment_color: u32,
    pub combine_alpha: TextureColorComponents,
    pub color_doubling: bool,
    pub wrap_modes: [WrapMode; 2],
}

impl TextureState {
    pub fn size(&self) -> usize {
        let width = self.width as usize;
        let height = self.height as usize;
        let stride = self.stride as usize;
        let bits_per_texel = self.format.bits_per_texel();

        match self.mode {
            TextureStorageMode::Normal => {
                (((height - 1) * stride + width) * bits_per_texel).div_ceil(8)
            }
            TextureStorageMode::Fast => height.div_ceil(8) * 8 * stride * bits_per_texel / 8,
        }
    }
}

pub struct ClutState {
    pub data: Vec<u8>,
    pub format: ColorFormat,
    pub shift: u8,
    pub mask: u8,
    pub offset: u8,
}

impl ClutState {
    pub fn entry(&self, index: u8) -> usize {
        ((index >> self.shift) & self.mask) as usize | self.offset as usize * CLUT_OFFSET_ENTRIES
    }
}

pub struct AlphaTestState {
    pub enabled: bool,
    pub function: TestFunction,
    pub reference: u8,
    pub mask: u8,
}

pub struct BlendingState {
    pub enabled: bool,
    pub src_factor: BlendFactorA,
    pub dst_factor: BlendFactorB,
    pub equation: BlendEquation,
    pub fixed_color_src: [u8; 3],
    pub fixed_color_dst: [u8; 3],
}

pub struct DepthState {
    pub write: bool,
    pub compare: TestFunction,
}

pub struct ColorWriteState {
    pub color: bool,
    pub alpha: bool,
}

pub struct StencilTestState {
    pub enabled: bool,
    pub function: TestFunction,
    pub stencil_fail_operation: StencilOperation,
    pub depth_fail_operation: StencilOperation,
    pub depth_pass_operation: StencilOperation,
    pub reference: u8,
    pub mask: u8,
    pub write_mask: u8,
}

pub struct RenderState {
    pub texture: Option<TextureState>,

    pub alpha_test: AlphaTestState,
    pub blending: BlendingState,
    pub stencil_test: StencilTestState,

    pub depth: DepthState,
    pub depth_address: Address,

    pub color_write: ColorWriteState,

    pub framebuffer_address: Address,
    pub framebuffer_width: u32,
    pub framebuffer_format: ColorFormat,
}

pub struct DisplayFramebuffer {
    pub address: Address,
    pub stride: u32,
}
