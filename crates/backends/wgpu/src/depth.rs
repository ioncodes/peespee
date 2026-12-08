use psp_core::ge::render::{DepthState, StencilOperation, StencilTestState, TestFunction};

pub(crate) const DEPTH_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Depth24PlusStencil8;

pub(crate) fn depth_stencil_state(
    depth: &DepthState,
    stencil: &StencilTestState,
) -> wgpu::DepthStencilState {
    let stencil_state = if stencil.enabled {
        let face = wgpu::StencilFaceState {
            compare: compare_function(stencil.function),
            fail_op: stencil_operation(stencil.stencil_fail_operation),
            depth_fail_op: stencil_operation(stencil.depth_fail_operation),
            pass_op: stencil_operation(stencil.depth_pass_operation),
        };
        wgpu::StencilState {
            front: face,
            back: face,
            read_mask: stencil.mask as u32,
            write_mask: stencil.write_mask as u32,
        }
    } else {
        wgpu::StencilState::default()
    };

    wgpu::DepthStencilState {
        format: DEPTH_FORMAT,
        depth_write_enabled: Some(depth.write),
        depth_compare: Some(compare_function(depth.compare)),
        stencil: stencil_state,
        bias: Default::default(),
    }
}

fn stencil_operation(operation: StencilOperation) -> wgpu::StencilOperation {
    match operation {
        StencilOperation::Keep => wgpu::StencilOperation::Keep,
        StencilOperation::Zero => wgpu::StencilOperation::Zero,
        StencilOperation::Replace => wgpu::StencilOperation::Replace,
        StencilOperation::Invert => wgpu::StencilOperation::Invert,
        StencilOperation::Increment => wgpu::StencilOperation::IncrementClamp,
        StencilOperation::Decrement => wgpu::StencilOperation::DecrementClamp,
        StencilOperation::Reserved => {
            tracing::error!("Unsupported stencil operation: {:?}", operation);
            wgpu::StencilOperation::Keep
        }
    }
}

fn compare_function(function: TestFunction) -> wgpu::CompareFunction {
    match function {
        TestFunction::Never => wgpu::CompareFunction::Never,
        TestFunction::Less => wgpu::CompareFunction::Less,
        TestFunction::Equal => wgpu::CompareFunction::Equal,
        TestFunction::LessEqual => wgpu::CompareFunction::LessEqual,
        TestFunction::Greater => wgpu::CompareFunction::Greater,
        TestFunction::NotEqual => wgpu::CompareFunction::NotEqual,
        TestFunction::GreaterEqual => wgpu::CompareFunction::GreaterEqual,
        TestFunction::Always => wgpu::CompareFunction::Always,
    }
}
