use std::ops::{Index, IndexMut};

use glam::Mat4;

use crate::ge::cmd::{
    BlendFactorA, BlendFactorB, ClearMode, Command, Opcode, StencilOperation, TestFunction,
    TexturePixelFormat,
};
use crate::ge::render::{
    AlphaTestState, BlendingState, ClutState, ColorWriteState, DepthState, Draw, RenderCommand,
    RenderState, StencilTestState, TextureState, Vertex,
};
use crate::mmio::VRAM_ADDR;
use crate::{Address, Memory};

const CLUT_SIZE: usize = 1024;
const CLUT_BLOCK_SIZE: usize = 32;

pub(super) struct State {
    pub(super) registers: Registers,

    pub(super) vertex_address: Address,

    pub(super) world_matrix: MatrixUpload<3>,
    pub(super) view_matrix: MatrixUpload<3>,
    pub(super) perspective_matrix: MatrixUpload<4>,

    pub(super) bones: BoneUpload,

    pub(super) bounding_box_visible: bool,

    clut: Vec<u8>,

    pub(super) render_commands: Vec<RenderCommand>,
}

impl State {
    pub(super) fn new() -> Self {
        Self {
            registers: Registers([Command::from(0); 256]),

            vertex_address: Address::NULL,

            world_matrix: MatrixUpload::new(Mat4::IDENTITY, 0),
            view_matrix: MatrixUpload::new(Mat4::IDENTITY, 0),
            perspective_matrix: MatrixUpload::new(Mat4::IDENTITY, 0),

            bones: BoneUpload::new(),

            bounding_box_visible: false,

            clut: vec![0; CLUT_SIZE],

            render_commands: Vec::new(),
        }
    }

    pub(super) fn process_command(&mut self, memory: &impl Memory, cmd: Command) {
        self.registers[cmd.opcode()] = cmd;

        match cmd.opcode() {
            Opcode::SetBoundingBox => {
                // TODO: do actual check
                self.bounding_box_visible = cmd.bbox_count() != 0;
            }

            Opcode::SetBoneMatrixNumber => {
                self.bones.index = cmd.bonen_num() as usize;
            }
            Opcode::SetBoneMatrixData => {
                self.bones.write(f32::from_bits(cmd.bone() << 8));
            }

            Opcode::SetWorldMatrixNumber => {
                self.world_matrix.index = cmd.num() as usize;
            }
            Opcode::SetViewMatrixNumber => {
                self.view_matrix.index = cmd.num() as usize;
            }
            Opcode::SetWorldMatrixData => {
                self.world_matrix.write(f32::from_bits(cmd.world() << 8));
            }
            Opcode::SetViewMatrixData => {
                self.view_matrix.write(f32::from_bits(cmd.view() << 8));
            }
            Opcode::SetPerspectiveMatrixNumber => {
                self.perspective_matrix.index = cmd.num() as usize;
            }
            Opcode::SetPerspectiveMatrixData => {
                self.perspective_matrix
                    .write(f32::from_bits(cmd.proj() << 8));
            }

            Opcode::SetVertexData => self.vertex_address = self.relative_address(cmd.vadr()),

            Opcode::ClutLoad => {
                let cbp = self.registers[Opcode::SetClutBufferBasePoint];
                let cbw = self.registers[Opcode::SetClutBufferBaseAddress];
                let address = Address(((cbw.base() as u32) << 24) + cbp.cbp()).physical();
                let size = (cmd.np() as usize * CLUT_BLOCK_SIZE).min(self.clut.len());
                memory.read(address, &mut self.clut[..size]);
            }
            Opcode::TextureFlush => {
                // TODO: could just delete this?
                self.render_commands.push(RenderCommand::FlushTextures);
            }

            Opcode::DrawPrimitive => {
                let vertices = self.decode_vertices(memory, cmd.count());
                let state = self.render_state(&vertices);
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

    fn render_state(&self, vertices: &[Vertex]) -> RenderState {
        let clear_mode = self.registers[Opcode::SetClearMode];
        let normal = clear_mode.set() == ClearMode::Normal;

        // texture
        let texture = if self.registers[Opcode::TextureEnable].tme() && normal {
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

            // env color
            let tec = self.registers[Opcode::SetTextureEnvironmentColor];

            // wrap mode
            let twrap = self.registers[Opcode::SetTextureWrapMode];

            Some(TextureState {
                address,
                width,
                height,
                stride,
                format,
                mode,
                clut,
                func: tfunc.txf(),
                environment_color: tec.raw(),
                combine_alpha: tfunc.tcc(),
                color_doubling: tfunc.cd(),
                wrap_modes: [twrap.wms(), twrap.wmt()],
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

        // blending
        let blend_params = self.registers[Opcode::SetAlphaBlendingParameters];
        let fixed_color_src = self.registers[Opcode::SetFixedColorA];
        let fixed_color_dst = self.registers[Opcode::SetFixedColorB];
        let blend_a = blend_params.blend_a();
        let blend_b = blend_params.blend_b();
        let blending = BlendingState {
            enabled: self.registers[Opcode::AlphaBlendingEnable].abe() && normal,
            src_factor: blend_a,
            dst_factor: blend_b,
            equation: blend_params.equ(),
            fixed_color_src: if blend_a == BlendFactorA::FixA {
                [
                    fixed_color_src.r(),
                    fixed_color_src.g(),
                    fixed_color_src.b(),
                ]
            } else {
                [0; 3]
            },
            fixed_color_dst: if blend_b == BlendFactorB::FixB {
                [
                    fixed_color_dst.r(),
                    fixed_color_dst.g(),
                    fixed_color_dst.b(),
                ]
            } else {
                [0; 3]
            },
        };

        // stencil testing
        let stencil_params = self.registers[Opcode::SetStencilTestParameters];
        let stencil_operation = self.registers[Opcode::SetStencilOperation];
        let write_mask = !self.registers[Opcode::SetPlaneMask2].pmsk2_amsk();
        let stencil_test = if normal {
            StencilTestState {
                enabled: self.registers[Opcode::StencilTestEnable].ste(),
                function: stencil_params.stf(),
                stencil_fail_operation: stencil_operation.sfail(),
                depth_fail_operation: stencil_operation.zfail(),
                depth_pass_operation: stencil_operation.zpass(),
                reference: stencil_params.sref(),
                mask: stencil_params.smsk(),
                write_mask,
            }
        } else {
            // a clear with alpha enabled replaces the stencil with the vertex alpha
            StencilTestState {
                enabled: clear_mode.aen(),
                function: TestFunction::Always,
                stencil_fail_operation: StencilOperation::Replace,
                depth_fail_operation: StencilOperation::Replace,
                depth_pass_operation: StencilOperation::Replace,
                reference: vertices.last().map_or(0, |vertex| vertex.color[3]),
                mask: u8::MAX,
                write_mask,
            }
        };

        // depth
        let zte = self.registers[Opcode::DepthTestEnable].zte();
        let depth = if normal {
            DepthState {
                write: zte && !self.registers[Opcode::DepthMask].zmsk(),
                compare: if zte {
                    self.registers[Opcode::SetDepthTestParameter].ztf()
                } else {
                    TestFunction::Always
                },
            }
        } else {
            DepthState {
                write: clear_mode.zen(),
                compare: TestFunction::Always,
            }
        };

        // framebuffer
        let framebuffer_address =
            Address(VRAM_ADDR + self.registers[Opcode::SetFrameBufferBasePoint].fbp());
        let framebuffer_width = self.registers[Opcode::SetFrameBufferWidthBase].fbw() as u32;
        let framebuffer_format = self.registers[Opcode::SetFramePixelFormat].fpf();

        // color write
        let color_write = if normal {
            ColorWriteState {
                color: true,
                alpha: true,
            }
        } else {
            ColorWriteState {
                color: clear_mode.cen(),
                alpha: clear_mode.aen(),
            }
        };

        RenderState {
            texture,

            alpha_test,
            blending,
            stencil_test,

            depth,
            depth_address: Address(
                VRAM_ADDR + self.registers[Opcode::SetDepthBufferBasePoint].zbp(),
            ),

            color_write,

            framebuffer_address,
            framebuffer_width,
            framebuffer_format,
        }
    }
}

pub(super) struct Registers([Command; 256]);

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

pub(super) struct MatrixUpload<const ROWS: usize> {
    pub(super) matrix: Mat4,
    pub(super) index: usize,
}

impl<const ROWS: usize> MatrixUpload<ROWS> {
    pub fn new(matrix: Mat4, index: usize) -> Self {
        Self { matrix, index }
    }

    pub fn write(&mut self, value: f32) {
        self.matrix.col_mut(self.index / ROWS)[self.index % ROWS] = value;
        self.index += 1;
    }
}

pub(super) struct BoneUpload {
    pub(super) matrices: [Mat4; Self::BONE_COUNT],
    pub(super) index: usize,
}

impl BoneUpload {
    const BONE_COUNT: usize = 8;
    const BONE_ELEMENTS: usize = 12;

    pub fn new() -> Self {
        Self {
            matrices: [Mat4::IDENTITY; Self::BONE_COUNT],
            index: 0,
        }
    }

    pub fn write(&mut self, value: f32) {
        let bone = self.index / Self::BONE_ELEMENTS;
        let element = self.index % Self::BONE_ELEMENTS;
        self.matrices[bone].col_mut(element / 3)[element % 3] = value;
        self.index += 1;
    }
}
