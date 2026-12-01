use std::ops::{Index, IndexMut};

use crate::ge::cmd::{
    ClearMode, Command, IndexType, ModelCoordinateType, NormalType, Opcode, TextureCoordinateType,
    TexturePixelFormat, TransformMode, VertexColorType, WeightType,
};
use crate::ge::render::{
    AlphaTestState, ClutState, Draw, RenderCommand, RenderState, TextureState, Vertex,
};
use crate::ge::vtx::VertexCursor;
use crate::mmio::VRAM_ADDR;
use crate::{Address, Memory};

const CLUT_SIZE: usize = 1024;
const CLUT_BLOCK_SIZE: usize = 32;

pub(super) struct State {
    registers: Registers,
    vertex_address: Address,
    clut: Vec<u8>,
    pub(super) render_commands: Vec<RenderCommand>,
}

impl State {
    pub(super) fn new() -> Self {
        Self {
            registers: Registers([Command::from(0); 256]),
            vertex_address: Address::NULL,
            clut: vec![0; CLUT_SIZE],
            render_commands: Vec::new(),
        }
    }

    pub(super) fn process_command(&mut self, memory: &impl Memory, cmd: Command) {
        self.registers[cmd.opcode()] = cmd;

        match cmd.opcode() {
            Opcode::TextureFlush => {
                self.render_commands.push(RenderCommand::FlushTextures);
            }
            Opcode::SetVertexData => self.vertex_address = self.relative_address(cmd.vadr()),
            Opcode::ClutLoad => {
                let cbp = self.registers[Opcode::SetClutBufferBasePoint];
                let cbw = self.registers[Opcode::SetClutBufferBaseAddress];
                let address = Address(((cbw.base() as u32) << 24) + cbp.cbp()).physical();
                let size = (cmd.np() as usize * CLUT_BLOCK_SIZE).min(self.clut.len());
                memory.read(address, &mut self.clut[..size]);
            }
            Opcode::DrawPrimitive => {
                let vertices = self.decode_vertices(memory, cmd.count());
                let state = self.render_state();
                self.render_commands.push(RenderCommand::Draw(Draw {
                    primitive: cmd.prim(),
                    vertices,
                    state,
                }));
            }
            _ => {}
        }
    }

    pub(super) fn relative_address(&self, address: u32) -> Address {
        let base = self.registers[Opcode::SetAddressBase].base() as u32;
        let offset = self.registers[Opcode::SetOffsetAddress].addr();
        Address(((base << 24) | address) + (offset << 8))
    }

    fn render_state(&self) -> RenderState {
        // texture
        let texture = if self.registers[Opcode::TextureEnable].tme()
            && self.registers[Opcode::SetClearMode].set() == ClearMode::Normal
        {
            let tbw = self.registers[Opcode::SetTextureBufferWidthBase0];
            let tbp = self.registers[Opcode::SetTextureBufferBasePoint0];
            let size = self.registers[Opcode::SetTextureSize0];
            let tfunc = self.registers[Opcode::SetTextureFunction];

            let address = Address(((tbw.base() as u32) << 24) + tbp.tbp()).physical();
            let width = 1 << size.tw() as u32;
            let height = 1 << size.th() as u32;
            let stride = tbw.tbw() as u32;
            let format = self.registers[Opcode::SetTexturePixelFormat].tpf();
            let mode = self.registers[Opcode::SetTextureMode].hsm();

            // clut
            let clut = matches!(
                format,
                TexturePixelFormat::Index4
                    | TexturePixelFormat::Index8
                    | TexturePixelFormat::Index16
                    | TexturePixelFormat::Index32
            )
            .then(|| {
                let clut = self.registers[Opcode::SetClut];
                ClutState {
                    data: self.clut.clone(),
                    format: clut.cpf(),
                    shift: clut.sft(),
                    mask: clut.msk(),
                    offset: clut.csa(),
                }
            });

            Some(TextureState {
                address,
                width,
                height,
                stride,
                format,
                mode,
                clut,
                func: tfunc.txf(),
            })
        } else {
            None
        };

        // alpha testing
        let atest = self.registers[Opcode::SetAlphaTestParameters];
        let alpha_test = AlphaTestState {
            enabled: self.registers[Opcode::AlphaTestEnable].ate(),
            function: atest.atf(),
            reference: atest.aref(),
            mask: atest.amsk(),
        };

        // framebuffer
        let framebuffer_address =
            Address(VRAM_ADDR + self.registers[Opcode::SetFrameBufferBasePoint].fbp());
        let framebuffer_width = self.registers[Opcode::SetFrameBufferWidthBase].fbw() as u32;
        let framebuffer_format = self.registers[Opcode::SetFramePixelFormat].fpf();

        RenderState {
            texture,

            alpha_test,

            framebuffer_address,
            framebuffer_width,
            framebuffer_format,
        }
    }

    fn decode_vertices(&mut self, memory: &impl Memory, count: u16) -> Vec<Vertex> {
        let vertex_type = self.registers[Opcode::SetVertexType];

        if vertex_type.tru() != TransformMode::Through
            || vertex_type.it() != IndexType::None
            || vertex_type.wt() != WeightType::None
            || vertex_type.nt() != NormalType::None
            || vertex_type.mc() != 0
            || !matches!(
                vertex_type.tt(),
                TextureCoordinateType::None
                    | TextureCoordinateType::Fixed16
                    | TextureCoordinateType::Float32
            )
            || !matches!(
                vertex_type.ct(),
                VertexColorType::None | VertexColorType::Color8888
            )
            || !matches!(
                vertex_type.vt(),
                ModelCoordinateType::Fixed16 | ModelCoordinateType::Float32
            )
        {
            tracing::error!("unsupported vertex type {:?}", vertex_type);
        }

        let mut vertices = Vec::with_capacity(count as usize);
        for _ in 0..count {
            let mut cursor = VertexCursor::new(memory, self.vertex_address);

            let uv = match vertex_type.tt() {
                TextureCoordinateType::Fixed16 => [cursor.read16() as f32, cursor.read16() as f32],
                TextureCoordinateType::Float32 => [
                    f32::from_bits(cursor.read32()),
                    f32::from_bits(cursor.read32()),
                ],
                _ => [0.0, 0.0],
            };

            let color = match vertex_type.ct() {
                VertexColorType::None => {
                    let color = self.registers[Opcode::SetModelColorAmbient];
                    let alpha = self.registers[Opcode::SetModelColorAlpha];
                    [color.r(), color.g(), color.b(), alpha.a()]
                }
                VertexColorType::Color8888 => cursor.read32().to_le_bytes(),
                _ => [0, 0, 0, 0],
            };

            let position = match vertex_type.vt() {
                ModelCoordinateType::Fixed16 if vertex_type.tru() == TransformMode::Through => [
                    cursor.read16() as i16 as f32,
                    cursor.read16() as i16 as f32,
                    cursor.read16() as f32,
                ],
                ModelCoordinateType::Float32 => [
                    f32::from_bits(cursor.read32()),
                    f32::from_bits(cursor.read32()),
                    f32::from_bits(cursor.read32()),
                ],
                _ => [0.0, 0.0, 0.0],
            };

            self.vertex_address = cursor.finish();
            vertices.push(Vertex {
                position,
                color,
                uv,
            });
        }

        vertices
    }
}

struct Registers([Command; 256]);

impl Index<Opcode> for Registers {
    type Output = Command;

    fn index(&self, opcode: Opcode) -> &Command {
        &self.0[opcode as usize]
    }
}

impl IndexMut<Opcode> for Registers {
    fn index_mut(&mut self, opcode: Opcode) -> &mut Command {
        &mut self.0[opcode as usize]
    }
}
