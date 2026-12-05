use psp_core::ge::render::{DepthState, TestFunction};

pub(crate) const DEPTH_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Depth16Unorm;

pub(crate) fn depth_stencil_state(depth: &DepthState) -> wgpu::DepthStencilState {
    wgpu::DepthStencilState {
        format: DEPTH_FORMAT,
        depth_write_enabled: Some(depth.write),
        depth_compare: Some(match depth.compare {
            TestFunction::Never => wgpu::CompareFunction::Never,
            TestFunction::Less => wgpu::CompareFunction::Less,
            TestFunction::Equal => wgpu::CompareFunction::Equal,
            TestFunction::LessEqual => wgpu::CompareFunction::LessEqual,
            TestFunction::Greater => wgpu::CompareFunction::Greater,
            TestFunction::NotEqual => wgpu::CompareFunction::NotEqual,
            TestFunction::GreaterEqual => wgpu::CompareFunction::GreaterEqual,
            TestFunction::Always => wgpu::CompareFunction::Always,
        }),
        stencil: Default::default(),
        bias: Default::default(),
    }
}
