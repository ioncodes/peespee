use psp_core::ge::render::{RenderState, Vertex, WrapMode};
use rustc_hash::FxHashMap;

use crate::texture::TEXTURE_FORMAT;
use crate::{blending, depth, wrap};

#[derive(Hash, PartialEq, Eq)]
struct PipelineKey(wgpu::BlendState, wgpu::DepthStencilState, wgpu::ColorWrites);

#[derive(Hash, PartialEq, Eq)]
struct SamplerKey(wgpu::AddressMode, wgpu::AddressMode);

pub(crate) struct Pipelines {
    shader: wgpu::ShaderModule,
    samplers: FxHashMap<SamplerKey, wgpu::Sampler>,

    texture_layout: wgpu::BindGroupLayout,
    uniform_layout: wgpu::BindGroupLayout,
    layout: wgpu::PipelineLayout,

    cache: FxHashMap<PipelineKey, wgpu::RenderPipeline>,
}

impl Pipelines {
    pub(crate) fn new(device: &wgpu::Device) -> Self {
        let shader = device.create_shader_module(wgpu::include_wgsl!("shaders/ubershader.wgsl"));

        let texture_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("texture"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
            ],
        });
        let uniform_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("uniform"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: true,
                    min_binding_size: Uniforms::BINDING_SIZE,
                },
                count: None,
            }],
        });
        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("pipeline"),
            bind_group_layouts: &[Some(&texture_layout), Some(&uniform_layout)],
            ..Default::default()
        });

        Self {
            shader,
            samplers: FxHashMap::default(),
            texture_layout,
            uniform_layout,
            layout,
            cache: FxHashMap::default(),
        }
    }

    pub(crate) fn get(
        &mut self,
        device: &wgpu::Device,
        state: &RenderState,
    ) -> (wgpu::RenderPipeline, wgpu::Color) {
        let (blend_state, blend_constant) = blending::blend_state(
            &state.blending,
            &state.stencil_test,
            state.framebuffer_format,
        );
        let depth_state = depth::depth_stencil_state(&state.depth, &state.stencil_test);

        let mut write_mask = wgpu::ColorWrites::empty();
        if state.color_write.color {
            write_mask |= wgpu::ColorWrites::COLOR;
        }
        if state.color_write.alpha {
            write_mask |= wgpu::ColorWrites::ALPHA;
        }

        let pipeline = self
            .cache
            .entry(PipelineKey(blend_state, depth_state.clone(), write_mask))
            .or_insert_with(|| {
                let vertex_layout = wgpu::VertexBufferLayout {
                    array_stride: size_of::<Vertex>() as wgpu::BufferAddress,
                    step_mode: wgpu::VertexStepMode::Vertex,
                    attributes: &wgpu::vertex_attr_array![
                        0 => Float32x4,
                        1 => Unorm8x4,
                        2 => Float32x2,
                    ],
                };

                device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                    label: Some("draw"),
                    layout: Some(&self.layout),
                    vertex: wgpu::VertexState {
                        module: &self.shader,
                        entry_point: Some("vs_main"),
                        compilation_options: Default::default(),
                        buffers: &[Some(vertex_layout)],
                    },
                    primitive: wgpu::PrimitiveState::default(),
                    depth_stencil: Some(depth_state),
                    multisample: wgpu::MultisampleState::default(),
                    fragment: Some(wgpu::FragmentState {
                        module: &self.shader,
                        entry_point: Some("fs_main"),
                        compilation_options: Default::default(),
                        targets: &[Some(wgpu::ColorTargetState {
                            format: TEXTURE_FORMAT,
                            blend: Some(blend_state),
                            write_mask,
                        })],
                    }),
                    multiview_mask: None,
                    cache: None,
                })
            })
            .clone();
        (pipeline, blend_constant)
    }

    pub(crate) fn texture_group(
        &mut self,
        device: &wgpu::Device,
        view: &wgpu::TextureView,
        wrap_modes: [WrapMode; 2],
    ) -> wgpu::BindGroup {
        let [address_mode_u, address_mode_v] = wrap_modes.map(wrap::wrap_mode);
        let sampler = self
            .samplers
            .entry(SamplerKey(address_mode_u, address_mode_v))
            .or_insert_with(|| {
                device.create_sampler(&wgpu::SamplerDescriptor {
                    label: Some("texture"),
                    address_mode_u,
                    address_mode_v,
                    ..Default::default()
                })
            });

        device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("texture"),
            layout: &self.texture_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(view),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(sampler),
                },
            ],
        })
    }

    pub(crate) fn uniform_group(
        &self,
        device: &wgpu::Device,
        buffer: &wgpu::Buffer,
    ) -> wgpu::BindGroup {
        device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("uniform"),
            layout: &self.uniform_layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                    buffer,
                    offset: 0,
                    size: Uniforms::BINDING_SIZE,
                }),
            }],
        })
    }
}

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub(crate) struct Uniforms {
    texture_enabled: u32,
    texture_function: u32,
    texture_combine_alpha: u32,
    texture_color_doubling: u32,

    environment_color: u32,

    alpha_test_enabled: u32,
    alpha_test_function: u32,
    alpha_test_reference: u32,
    alpha_test_mask: u32,

    stencil_value: f32,
}

impl Uniforms {
    const BINDING_SIZE: Option<wgpu::BufferSize> =
        wgpu::BufferSize::new(size_of::<Self>() as wgpu::BufferAddress);

    pub(crate) fn from_render_state(state: &RenderState) -> Self {
        let (_, stencil_value) =
            blending::stencil_alpha(&state.stencil_test, state.framebuffer_format);

        Self {
            texture_enabled: state.texture.is_some() as u32,
            texture_function: state.texture.as_ref().map(|t| t.func as u32).unwrap_or(0),
            texture_combine_alpha: state
                .texture
                .as_ref()
                .map(|t| t.combine_alpha as u32)
                .unwrap_or(0),
            texture_color_doubling: state
                .texture
                .as_ref()
                .map(|t| t.color_doubling as u32)
                .unwrap_or(0),

            environment_color: state
                .texture
                .as_ref()
                .map(|t| t.environment_color)
                .unwrap_or(0),

            alpha_test_enabled: state.alpha_test.enabled as u32,
            alpha_test_function: state.alpha_test.function as u32,
            alpha_test_reference: state.alpha_test.reference as u32,
            alpha_test_mask: state.alpha_test.mask as u32,

            stencil_value,
        }
    }
}
