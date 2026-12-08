use std::ops::Range;

use psp_core::ge::render::Vertex;
use wgpu::util::DeviceExt;

use crate::pipeline::{Pipelines, Uniforms};

pub(crate) struct Frame {
    draws: Vec<FrameDraw>,
    vertices: Vec<Vertex>,
    uniforms: Vec<u8>,
    uniform_alignment: usize,
}

impl Frame {
    pub(crate) fn new(device: &wgpu::Device) -> Self {
        Self {
            draws: Vec::new(),
            vertices: Vec::new(),
            uniforms: Vec::new(),
            uniform_alignment: device.limits().min_uniform_buffer_offset_alignment as usize,
        }
    }

    pub(crate) fn push(
        &mut self,
        vertices: &[Vertex],
        uniforms: &Uniforms,
        texture: wgpu::BindGroup,
        (pipeline, blend_constant): (wgpu::RenderPipeline, wgpu::Color),
        target: wgpu::TextureView,
        depth: wgpu::TextureView,
        stencil_reference: u8,
    ) {
        let vertex_start = self.vertices.len() as u32;
        self.vertices.extend_from_slice(vertices);

        let uniform_offset = self.uniforms.len().next_multiple_of(self.uniform_alignment);
        self.uniforms.resize(uniform_offset, 0);
        self.uniforms
            .extend_from_slice(bytemuck::bytes_of(uniforms));

        self.draws.push(FrameDraw {
            vertices: vertex_start..self.vertices.len() as u32,
            uniform_offset: uniform_offset as u32,
            texture,
            pipeline,
            blend_constant,
            target,
            depth,
            stencil_reference: stencil_reference as u32,
        });
    }

    pub(crate) fn flush(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        pipelines: &Pipelines,
    ) {
        if self.draws.is_empty() {
            return;
        }

        let vertex_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("vertex buffer"),
            contents: bytemuck::cast_slice(&self.vertices),
            usage: wgpu::BufferUsages::VERTEX,
        });
        let uniform_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("uniforms"),
            contents: &self.uniforms,
            usage: wgpu::BufferUsages::UNIFORM,
        });
        let uniform_group = pipelines.uniform_group(device, &uniform_buffer);

        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
        for draws in self
            .draws
            .chunk_by(|a, b| a.target == b.target && a.depth == b.depth)
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("draw"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &draws[0].target,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Load,
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &draws[0].depth,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Load,
                        store: wgpu::StoreOp::Store,
                    }),
                    stencil_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Load,
                        store: wgpu::StoreOp::Store,
                    }),
                }),
                ..Default::default()
            });
            pass.set_vertex_buffer(0, vertex_buffer.slice(..));

            for draw in draws {
                pass.set_pipeline(&draw.pipeline);
                pass.set_stencil_reference(draw.stencil_reference);
                pass.set_blend_constant(draw.blend_constant);
                pass.set_bind_group(0, &draw.texture, &[]);
                pass.set_bind_group(1, &uniform_group, &[draw.uniform_offset]);
                pass.draw(draw.vertices.clone(), 0..1);
            }
        }
        queue.submit([encoder.finish()]);

        self.draws.clear();
        self.vertices.clear();
        self.uniforms.clear();
    }
}

struct FrameDraw {
    vertices: Range<u32>,
    uniform_offset: u32,
    texture: wgpu::BindGroup,
    pipeline: wgpu::RenderPipeline,
    blend_constant: wgpu::Color,
    target: wgpu::TextureView,
    depth: wgpu::TextureView,
    stencil_reference: u32,
}
