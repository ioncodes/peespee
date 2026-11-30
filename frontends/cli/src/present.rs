use psp_core::ge::render::Renderer;
use software_renderer::SoftwareRenderer;
use wgpu_renderer::WgpuRenderer;

pub enum Frame<'a> {
    Pixels(&'a [u8]),
    Texture(&'a wgpu::TextureView),
}

pub trait Present: Renderer {
    fn new(device: &wgpu::Device, queue: &wgpu::Queue) -> Self;
    fn frame(&self) -> Frame<'_>;
}

impl Present for SoftwareRenderer {
    fn new(_device: &wgpu::Device, _queue: &wgpu::Queue) -> Self {
        SoftwareRenderer::new()
    }

    fn frame(&self) -> Frame<'_> {
        Frame::Pixels(self.frame())
    }
}

impl Present for WgpuRenderer {
    fn new(device: &wgpu::Device, queue: &wgpu::Queue) -> Self {
        WgpuRenderer::new(device.clone(), queue.clone())
    }

    fn frame(&self) -> Frame<'_> {
        Frame::Texture(self.frame())
    }
}
