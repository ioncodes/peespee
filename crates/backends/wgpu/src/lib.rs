mod blending;
mod depth;
mod frame;
mod framebuffer;
mod pipeline;
mod primitive;
mod texture;
mod wrap;

use psp_core::Mmio;
use psp_core::ge::render::{DisplayFramebuffer, RenderCommand, Renderer, WrapMode};

use crate::frame::Frame;
use crate::framebuffer::Framebuffers;
use crate::pipeline::{Pipelines, Uniforms};
use crate::texture::Textures;

pub struct WgpuRenderer {
    device: wgpu::Device,
    queue: wgpu::Queue,

    pipelines: Pipelines,
    textures: Textures,
    framebuffers: Framebuffers,
    frame: Frame,
}

impl WgpuRenderer {
    pub fn new(device: wgpu::Device, queue: wgpu::Queue) -> Self {
        Self {
            pipelines: Pipelines::new(&device),
            textures: Textures::new(&device),
            framebuffers: Framebuffers::new(&device),
            frame: Frame::new(&device),
            device,
            queue,
        }
    }

    pub fn frame(&self) -> &wgpu::TextureView {
        self.framebuffers.frame()
    }
}

impl Renderer for WgpuRenderer {
    fn submit(&mut self, memory: &Mmio, commands: &[RenderCommand]) {
        for command in commands {
            let RenderCommand::Draw(draw) = command else {
                continue;
            };
            let vertices = primitive::normalize(draw.primitive, &draw.vertices);
            if vertices.is_empty() {
                continue;
            }

            let (texture_view, wrap_modes) = match &draw.state.texture {
                Some(texture) => {
                    let view = match self.framebuffers.get(texture.address) {
                        Some(framebuffer) => framebuffer.clone(),
                        None => self
                            .textures
                            .view(&self.device, &self.queue, memory, texture),
                    };
                    (view, texture.wrap_modes)
                }
                None => (self.textures.dummy.clone(), [WrapMode::Repeat; 2]),
            };
            let target = self
                .framebuffers
                .target(
                    &self.device,
                    &self.queue,
                    memory,
                    draw.state.framebuffer_address,
                    draw.state.framebuffer_width,
                )
                .clone();
            let depth = self
                .framebuffers
                .depth(&self.device, draw.state.depth_address)
                .clone();

            self.frame.push(
                &vertices,
                &Uniforms::from_render_state(&draw.state),
                self.pipelines
                    .texture_group(&self.device, &texture_view, wrap_modes),
                self.pipelines.get(
                    &self.device,
                    &draw.state.blending,
                    &draw.state.depth,
                    &draw.state.color_write,
                ),
                target,
                depth,
            );
        }
    }

    fn present(&mut self, memory: &Mmio, framebuffer: &DisplayFramebuffer) {
        self.frame.flush(&self.device, &self.queue, &self.pipelines);
        self.framebuffers.display(&self.queue, memory, framebuffer);
    }
}
