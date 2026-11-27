use core::display::{DISPLAY_HEIGHT, DISPLAY_WIDTH};
use core::ge::render::{DisplayFramebuffer, Primitive, RenderCommand, Renderer, Vertex};
use core::{Address, Memory, Mmio};
use std::collections::HashMap;

use wgpu::util::DeviceExt;

const FRAMEBUFFER_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;

pub struct WgpuRenderer {
    device: wgpu::Device,
    queue: wgpu::Queue,
    pipeline: wgpu::RenderPipeline,

    framebuffers: HashMap<Address, wgpu::TextureView>,
    displayed: Address,

    display_texture: wgpu::Texture,
    display_view: wgpu::TextureView,
    upload: Upload,
}

impl WgpuRenderer {
    pub fn new(device: wgpu::Device, queue: wgpu::Queue) -> Self {
        let layout = wgpu::VertexBufferLayout {
            array_stride: size_of::<Vertex>() as wgpu::BufferAddress,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &wgpu::vertex_attr_array![0 => Float32x3, 1 => Unorm8x4],
        };

        let shader = device.create_shader_module(wgpu::include_wgsl!("shader.wgsl"));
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

        let display_texture = create_display_texture(
            &device,
            "display",
            wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        );
        let display_view = display_texture.create_view(&wgpu::TextureViewDescriptor::default());

        Self {
            device,
            queue,
            pipeline,
            framebuffers: HashMap::new(),
            displayed: Address::NULL,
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
}

impl Renderer for WgpuRenderer {
    fn submit(&mut self, memory: &Mmio, commands: &[RenderCommand]) {
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor::default());

        for command in commands {
            let RenderCommand::Draw(draw) = command;

            let address = draw.state.framebuffer_address;
            let view = self.framebuffers.entry(address).or_insert_with(|| {
                let texture = create_display_texture(
                    &self.device,
                    "framebuffer",
                    wgpu::TextureUsages::RENDER_ATTACHMENT
                        | wgpu::TextureUsages::TEXTURE_BINDING
                        | wgpu::TextureUsages::COPY_DST,
                );
                self.upload.write(
                    &self.queue,
                    memory,
                    &texture,
                    address,
                    draw.state.framebuffer_width,
                );
                texture.create_view(&wgpu::TextureViewDescriptor::default())
            });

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

            let buffer = self
                .device
                .create_buffer_init(&wgpu::util::BufferInitDescriptor {
                    label: Some("vertex buffer"),
                    contents: bytemuck::cast_slice(&vertices),
                    usage: wgpu::BufferUsages::VERTEX,
                });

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
            pass.set_vertex_buffer(0, buffer.slice(..));

            pass.draw(0..vertices.len() as u32, 0..1);
        }

        self.queue.submit([encoder.finish()]);
    }

    fn present(&mut self, memory: &Mmio, framebuffer: &DisplayFramebuffer) {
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

fn rectangles_to_triangles(vertices: &[Vertex]) -> Vec<Vertex> {
    let (rectangles, _) = vertices.as_chunks::<2>();
    rectangles
        .iter()
        .flat_map(|[start, end]| {
            let [x0, y0, _] = start.position;
            let [x1, y1, _] = end.position;
            let corner = |x, y| Vertex {
                position: [x, y, 0.0],
                color: end.color,
                uv: start.uv,
            };

            [
                corner(x0, y0),
                corner(x1, y0),
                corner(x0, y1),
                corner(x1, y0),
                corner(x1, y1),
                corner(x0, y1),
            ]
        })
        .collect()
}

fn create_display_texture(
    device: &wgpu::Device,
    label: &str,
    usage: wgpu::TextureUsages,
) -> wgpu::Texture {
    device.create_texture(&wgpu::TextureDescriptor {
        label: Some(label),
        size: wgpu::Extent3d {
            width: DISPLAY_WIDTH,
            height: DISPLAY_HEIGHT,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: FRAMEBUFFER_FORMAT,
        usage,
        view_formats: &[],
    })
}
