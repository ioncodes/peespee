use crate::ge::cmd::{
    IndexType, ModelCoordinateType, NormalType, Opcode, TextureCoordinateType, TransformMode,
    VertexColorType, WeightType,
};
use crate::ge::render::Vertex;
use crate::ge::state::State;
use crate::{Address, Memory};

impl State {
    pub(super) fn decode_vertices(&mut self, memory: &impl Memory, count: u16) -> Vec<Vertex> {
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
                ModelCoordinateType::Float32 if vertex_type.tru() == TransformMode::Through => [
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

pub struct VertexCursor<'a, M> {
    memory: &'a M,
    address: Address,
    max_align: u32,
}

impl<'a, M: Memory> VertexCursor<'a, M> {
    pub fn new(memory: &'a M, address: Address) -> Self {
        Self {
            memory,
            address,
            max_align: 1,
        }
    }

    pub fn read16(&mut self) -> u16 {
        self.address = self.address.align_up(2);
        let value = self.memory.read16(self.address);
        self.address += 2;
        self.max_align = self.max_align.max(2);
        value
    }

    pub fn read32(&mut self) -> u32 {
        self.address = self.address.align_up(4);
        let value = self.memory.read32(self.address);
        self.address += 4;
        self.max_align = self.max_align.max(4);
        value
    }

    pub fn finish(self) -> Address {
        self.address.align_up(self.max_align)
    }
}
