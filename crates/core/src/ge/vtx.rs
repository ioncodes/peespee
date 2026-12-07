use glam::{Vec3, Vec4};

use crate::ge::cmd::{
    IndexType, ModelCoordinateType, NormalType, Opcode, PackedColor4444, PackedColor5551,
    PackedColor5650, TextureCoordinateType, TransformMode, VertexColorType, WeightType,
};
use crate::ge::render::Vertex;
use crate::ge::state::State;
use crate::{Address, Memory};

const FIXED8_SCALE: f32 = 128.0;
const FIXED16_SCALE: f32 = 32768.0;

impl State {
    pub(super) fn decode_vertices(&mut self, memory: &impl Memory, count: u16) -> Vec<Vertex> {
        let vertex_type = self.registers[Opcode::SetVertexType];

        if vertex_type.it() != IndexType::None
            || vertex_type.wt() != WeightType::None
            || vertex_type.nt() != NormalType::None
            || vertex_type.mc() != 0
            || !matches!(
                vertex_type.tt(),
                TextureCoordinateType::None
                    | TextureCoordinateType::Fixed8
                    | TextureCoordinateType::Fixed16
                    | TextureCoordinateType::Float32
            )
            || vertex_type.ct() == VertexColorType::Reserved
            || !matches!(
                (vertex_type.vt(), vertex_type.tru()),
                (ModelCoordinateType::Fixed8, TransformMode::Normal)
                    | (
                        ModelCoordinateType::Fixed16 | ModelCoordinateType::Float32,
                        _
                    )
            )
        {
            tracing::error!("unsupported vertex type {:?}", vertex_type);
        }

        let su = f32::from_bits(self.registers[Opcode::SetTextureScaleU].su() << 8);
        let sv = f32::from_bits(self.registers[Opcode::SetTextureScaleV].sv() << 8);
        let tu = f32::from_bits(self.registers[Opcode::SetTextureOffsetU].tu() << 8);
        let tv = f32::from_bits(self.registers[Opcode::SetTextureOffsetV].tv() << 8);
        let width = 1 << self.registers[Opcode::SetTextureSize0].tw();
        let height = 1 << self.registers[Opcode::SetTextureSize0].th();

        let mut vertices = Vec::with_capacity(count as usize);
        for _ in 0..count {
            let mut cursor = VertexCursor::new(memory, self.vertex_address);

            let mut weights = [0.0; 8];
            for idx in 0..=vertex_type.wc() {
                match vertex_type.wt() {
                    WeightType::None => {}
                    WeightType::Fixed8 => {
                        weights[idx as usize] = cursor.read8() as f32 / FIXED8_SCALE
                    }
                    WeightType::Fixed16 => {
                        weights[idx as usize] = cursor.read16() as f32 / FIXED16_SCALE
                    }
                    WeightType::Float32 => weights[idx as usize] = f32::from_bits(cursor.read32()),
                }
            }

            let mut uv = match vertex_type.tt() {
                TextureCoordinateType::Fixed8 if vertex_type.tru() == TransformMode::Through => {
                    [cursor.read8() as f32, cursor.read8() as f32]
                }
                TextureCoordinateType::Fixed8 if vertex_type.tru() == TransformMode::Normal => [
                    cursor.read8() as f32 / FIXED8_SCALE,
                    cursor.read8() as f32 / FIXED8_SCALE,
                ],
                TextureCoordinateType::Fixed16 if vertex_type.tru() == TransformMode::Through => {
                    [cursor.read16() as f32, cursor.read16() as f32]
                }
                TextureCoordinateType::Fixed16 if vertex_type.tru() == TransformMode::Normal => [
                    cursor.read16() as f32 / FIXED16_SCALE,
                    cursor.read16() as f32 / FIXED16_SCALE,
                ],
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
                VertexColorType::Color5650 => PackedColor5650::from(cursor.read16()).rgba(),
                VertexColorType::Color5551 => PackedColor5551::from(cursor.read16()).rgba(),
                VertexColorType::Color4444 => PackedColor4444::from(cursor.read16()).rgba(),
                VertexColorType::Reserved => [0; 4],
            };

            // TODO: lol
            match vertex_type.nt() {
                NormalType::Fixed8 => {
                    cursor.read8();
                    cursor.read8();
                    cursor.read8();
                }
                NormalType::Fixed16 => {
                    cursor.read16();
                    cursor.read16();
                    cursor.read16();
                }
                NormalType::Float32 => {
                    cursor.read32();
                    cursor.read32();
                    cursor.read32();
                }
                _ => {}
            }

            let mut position = match vertex_type.vt() {
                ModelCoordinateType::Fixed8 if vertex_type.tru() == TransformMode::Normal => [
                    cursor.read8() as i8 as f32 / FIXED8_SCALE,
                    cursor.read8() as i8 as f32 / FIXED8_SCALE,
                    cursor.read8() as i8 as f32 / FIXED8_SCALE,
                    1.0,
                ],
                ModelCoordinateType::Fixed16 if vertex_type.tru() == TransformMode::Through => [
                    cursor.read16() as i16 as f32,
                    cursor.read16() as i16 as f32,
                    cursor.read16() as f32,
                    1.0,
                ],
                ModelCoordinateType::Fixed16 => [
                    cursor.read16() as i16 as f32 / FIXED16_SCALE,
                    cursor.read16() as i16 as f32 / FIXED16_SCALE,
                    cursor.read16() as i16 as f32 / FIXED16_SCALE,
                    1.0,
                ],
                ModelCoordinateType::Float32 => [
                    f32::from_bits(cursor.read32()),
                    f32::from_bits(cursor.read32()),
                    f32::from_bits(cursor.read32()),
                    1.0,
                ],
                _ => [0.0, 0.0, 0.0, 1.0],
            };

            if vertex_type.wt() != WeightType::None {
                let mut p = Vec3::ZERO;
                let model = Vec3::new(position[0], position[1], position[2]);

                for i in 0..=vertex_type.wc() as usize {
                    p += weights[i] * self.bones.matrices[i].transform_point3(model);
                }
                
                position = [p.x, p.y, p.z, 1.0];
            }

            if vertex_type.tru() != TransformMode::Through {
                position = self.transform_vertex(position.into()).into();
                uv = [
                    (uv[0] * su + tu) * width as f32,
                    (uv[1] * sv + tv) * height as f32,
                ]
            }

            self.vertex_address = cursor.finish();
            vertices.push(Vertex {
                position,
                color,
                uv,
            });
        }

        vertices
    }

    fn transform_vertex(&self, position: Vec4) -> Vec4 {
        let viewport_scale = Vec3::new(
            f32::from_bits(self.registers[Opcode::SetViewportSx].sx() << 8),
            f32::from_bits(self.registers[Opcode::SetViewportSy].sy() << 8),
            f32::from_bits(self.registers[Opcode::SetViewportSz].sz() << 8),
        );
        let viewport_center = Vec3::new(
            f32::from_bits(self.registers[Opcode::SetViewportTx].tx() << 8),
            f32::from_bits(self.registers[Opcode::SetViewportTy].ty() << 8),
            f32::from_bits(self.registers[Opcode::SetViewportTz].tz() << 8),
        );
        let screen_offset = Vec3::new(
            self.registers[Opcode::SetScreenOffsetX].offx() as f32 / 16.0,
            self.registers[Opcode::SetScreenOffsetY].offy() as f32 / 16.0,
            0.0,
        );

        let clip = self.perspective_matrix.matrix
            * self.view_matrix.matrix
            * self.world_matrix.matrix
            * position;
        let ndc = clip.truncate() / clip.w;

        (ndc * viewport_scale + viewport_center - screen_offset).extend(clip.w)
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

    pub fn read8(&mut self) -> u8 {
        let value = self.memory.read8(self.address);
        self.address += 1;
        self.max_align = self.max_align.max(1);
        value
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
