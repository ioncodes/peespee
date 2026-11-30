mod texture;

use std::collections::HashMap;

use psp_core::display::{DISPLAY_HEIGHT, DISPLAY_WIDTH};
use psp_core::ge::render::{
    DisplayFramebuffer, Primitive, RenderCommand, Renderer, TestFunction, TextureState, Vertex,
};
use psp_core::{Address, Memory, Mmio};
use rustc_hash::FxHashMap;
use wgpu::util::DeviceExt;

use crate::texture::TextureKey;

const FRAMEBUFFER_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;

pub struct WgpuRenderer {
    device: wgpu::Device,
    queue: wgpu::Queue,
    pipeline: wgpu::RenderPipeline,
    encoder: Option<wgpu::CommandEncoder>,

    framebuffers: HashMap<Address, wgpu::TextureView>,
    displayed: Address,

    texture_cache: FxHashMap<TextureKey, wgpu::TextureView>,

    sampler: wgpu::Sampler,
    dummy_view: wgpu::TextureView,

    display_texture: wgpu::Texture,
    display_view: wgpu::TextureView,
    upload: Upload,
}

impl WgpuRenderer {
    pub fn new(device: wgpu::Device, queue: wgpu::Queue) -> Self {
        let layout = wgpu::VertexBufferLayout {
            array_stride: size_of::<Vertex>() as wgpu::BufferAddress,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &wgpu::vertex_attr_array![0 => Float32x3, 1 => Unorm8x4, 2 => Float32x2],
        };

        let shader = device.create_shader_module(wgpu::include_wgsl!("shaders/ubershader.wgsl"));
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("draw"),
            layout: None,
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_main"),
                compilation_options: Default::default(),
                buffers: &[Some(layout)],
            },
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs_main"),
                compilation_options: Default::default(),
                targets: &[Some(FRAMEBUFFER_FORMAT.into())],
            }),
            multiview_mask: None,
            cache: None,
        });

        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("texture"),
            ..Default::default()
        });

        let dummy_texture = device.create_texture(&texture_descriptor(
            "dummy",
            1,
            1,
            wgpu::TextureUsages::TEXTURE_BINDING,
        ));
        let dummy_view = dummy_texture.create_view(&wgpu::TextureViewDescriptor::default());

        let display_texture = device.create_texture(&texture_descriptor(
            "display",
            DISPLAY_WIDTH,
            DISPLAY_HEIGHT,
            wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        ));
        let display_view = display_texture.create_view(&wgpu::TextureViewDescriptor::default());

        Self {
            device,
            queue,
            pipeline,
            encoder: None,
            framebuffers: HashMap::new(),
            displayed: Address::NULL,
            texture_cache: FxHashMap::default(),
            sampler,
            dummy_view,
            display_texture,
            display_view,
            upload: Upload {
                bytes: vec![0; (DISPLAY_WIDTH * DISPLAY_HEIGHT * 4) as usize],
            },
        }
    }

    pub fn frame(&self) -> &wgpu::TextureView {
        self.framebuffers
            .get(&self.displayed)
            .unwrap_or(&self.display_view)
    }

    fn framebuffer(&mut self, memory: &Mmio, address: Address, stride: u32) -> &wgpu::TextureView {
        self.framebuffers.entry(address).or_insert_with(|| {
            let texture = self.device.create_texture(&texture_descriptor(
                "framebuffer",
                DISPLAY_WIDTH,
                DISPLAY_HEIGHT,
                wgpu::TextureUsages::RENDER_ATTACHMENT
                    | wgpu::TextureUsages::TEXTURE_BINDING
                    | wgpu::TextureUsages::COPY_DST,
            ));
            self.upload
                .write(&self.queue, memory, &texture, address, stride);
            texture.create_view(&wgpu::TextureViewDescriptor::default())
        })
    }

    fn texture(&mut self, memory: &Mmio, texture: &TextureState) -> wgpu::TextureView {
        self.texture_cache
            .entry(TextureKey::from_state(texture))
            .or_insert_with(|| {
                let pixels = texture::decode_texture(memory, texture);
                self.device
                    .create_texture_with_data(
                        &self.queue,
                        &texture_descriptor(
                            "texture",
                            texture.width,
                            texture.height,
                            wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
                        ),
                        wgpu::util::TextureDataOrder::LayerMajor,
                        bytemuck::cast_slice(&pixels),
                    )
                    .create_view(&wgpu::TextureViewDescriptor::default())
            })
            .clone()
    }
}

impl Renderer for WgpuRenderer {
    fn submit(&mut self, memory: &Mmio, commands: &[RenderCommand]) {
        let mut encoder = self.encoder.take().unwrap_or_else(|| {
            self.device
                .create_command_encoder(&wgpu::CommandEncoderDescriptor::default())
        });

        for command in commands {
            let draw = match command {
                RenderCommand::Draw(draw) => draw,
                RenderCommand::FlushTextures => {
                    self.texture_cache.clear();
                    continue;
                }
            };

            let vertices = match draw.primitive {
                Primitive::Rectangles => rectangles_to_triangles(&draw.vertices),
                primitive => {
                    tracing::error!("unsupported primitive {primitive:?}");
                    continue;
                }
            };
            if vertices.is_empty() {
                continue;
            }

            let (texture_enabled, texture_view) = match &draw.state.texture {
                Some(texture) => (true, self.texture(memory, texture)),
                None => (false, self.dummy_view.clone()),
            };

            let alpha_test = &draw.state.alpha_test;
            let uniforms = Uniforms {
                texture_enabled,

                alpha_test_enabled: alpha_test.enabled,
                alpha_test_function: alpha_test.function,
                alpha_test_reference: alpha_test.reference,
                alpha_test_mask: alpha_test.mask,
            };
            let uniform_buffer =
                self.device
                    .create_buffer_init(&wgpu::util::BufferInitDescriptor {
                        label: Some("uniforms"),
                        contents: &uniforms.to_bytes(),
                        usage: wgpu::BufferUsages::UNIFORM,
                    });

            let bind_group = self.device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("draw"),
                layout: &self.pipeline.get_bind_group_layout(0),
                entries: &[
                    wgpu::BindGroupEntry {
                        binding: 0,
                        resource: wgpu::BindingResource::TextureView(&texture_view),
                    },
                    wgpu::BindGroupEntry {
                        binding: 1,
                        resource: wgpu::BindingResource::Sampler(&self.sampler),
                    },
                    wgpu::BindGroupEntry {
                        binding: 2,
                        resource: uniform_buffer.as_entire_binding(),
                    },
                ],
            });

            let buffer = self
                .device
                .create_buffer_init(&wgpu::util::BufferInitDescriptor {
                    label: Some("vertex buffer"),
                    contents: bytemuck::cast_slice(&vertices),
                    usage: wgpu::BufferUsages::VERTEX,
                });

            let view = self.framebuffer(
                memory,
                draw.state.framebuffer_address,
                draw.state.framebuffer_width,
            );
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("draw"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Load,
                        store: wgpu::StoreOp::Store,
                    },
                })],
                ..Default::default()
            });
            pass.set_pipeline(&self.pipeline);
            pass.set_bind_group(0, &bind_group, &[]);
            pass.set_vertex_buffer(0, buffer.slice(..));

            pass.draw(0..vertices.len() as u32, 0..1);
        }

        self.encoder = Some(encoder);
    }

    fn present(&mut self, memory: &Mmio, framebuffer: &DisplayFramebuffer) {
        if let Some(encoder) = self.encoder.take() {
            self.queue.submit([encoder.finish()]);
        }

        self.displayed = framebuffer.address;
        if self.framebuffers.contains_key(&framebuffer.address) {
            return;
        }

        self.upload.write(
            &self.queue,
            memory,
            &self.display_texture,
            framebuffer.address,
            framebuffer.stride,
        );
    }
}

struct Upload {
    bytes: Vec<u8>,
}

impl Upload {
    fn write(
        &mut self,
        queue: &wgpu::Queue,
        memory: &Mmio,
        texture: &wgpu::Texture,
        address: Address,
        stride: u32,
    ) {
        let bytes_per_row = DISPLAY_WIDTH * 4;
        for (y, row) in self
            .bytes
            .chunks_exact_mut(bytes_per_row as usize)
            .enumerate()
        {
            memory.read(address.wrapping_add(y * (stride * 4) as usize), row);
        }
        queue.write_texture(
            texture.as_image_copy(),
            &self.bytes,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(bytes_per_row),
                rows_per_image: Some(DISPLAY_HEIGHT),
            },
            texture.size(),
        );
    }
}

struct Uniforms {
    texture_enabled: bool,

    alpha_test_enabled: bool,
    alpha_test_function: TestFunction,
    alpha_test_reference: u8,
    alpha_test_mask: u8,
}

impl Uniforms {
    fn to_bytes(&self) -> [u8; 20] {
        bytemuck::cast([
            self.texture_enabled as u32,
            self.alpha_test_enabled as u32,
            self.alpha_test_function as u32,
            self.alpha_test_reference as u32,
            self.alpha_test_mask as u32,
        ])
    }
}

fn rectangles_to_triangles(vertices: &[Vertex]) -> Vec<Vertex> {
    let (rectangles, _) = vertices.as_chunks::<2>();
    rectangles
        .iter()
        .flat_map(|[start, end]| {
            let corner = |horizontal: &Vertex, vertical: &Vertex| Vertex {
                position: [horizontal.position[0], vertical.position[1], 0.0],
                color: end.color,
                uv: [horizontal.uv[0], vertical.uv[1]],
            };

            [
                corner(start, start),
                corner(end, start),
                corner(start, end),
                corner(end, start),
                corner(end, end),
                corner(start, end),
            ]
        })
        .collect()
}

fn texture_descriptor(
    label: &str,
    width: u32,
    height: u32,
    usage: wgpu::TextureUsages,
) -> wgpu::TextureDescriptor<'_> {
    wgpu::TextureDescriptor {
        label: Some(label),
        size: wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: FRAMEBUFFER_FORMAT,
        usage,
        view_formats: &[],
    }
}
