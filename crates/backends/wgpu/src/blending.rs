use psp_core::ge::render::{
    BlendEquation, BlendFactorA, BlendFactorB, BlendingState, ColorFormat, StencilOperation,
    StencilTestState,
};
use wgpu::{BlendFactor, BlendOperation};

pub fn blend_state(
    blending: &BlendingState,
    stencil: &StencilTestState,
    framebuffer_format: ColorFormat,
) -> (wgpu::BlendState, wgpu::Color) {
    let (alpha, _) = stencil_alpha(stencil, framebuffer_format);

    if !blending.enabled {
        let state = wgpu::BlendState {
            color: wgpu::BlendComponent::REPLACE,
            alpha,
        };
        return (state, wgpu::Color::BLACK);
    }

    let fixed_color = |color: [u8; 3]| match color {
        [0xFF, 0xFF, 0xFF] => BlendFactor::One,
        [0x00, 0x00, 0x00] => BlendFactor::Zero,
        _ => BlendFactor::Constant,
    };

    let src = match blending.src_factor {
        BlendFactorA::DestinationColor => BlendFactor::Dst,
        BlendFactorA::InverseDestinationColor => BlendFactor::OneMinusDst,
        BlendFactorA::SourceAlpha => BlendFactor::Src1Alpha,
        BlendFactorA::InverseSourceAlpha => BlendFactor::OneMinusSrc1Alpha,
        BlendFactorA::DestinationAlpha => BlendFactor::DstAlpha,
        BlendFactorA::InverseDestinationAlpha => BlendFactor::OneMinusDstAlpha,
        BlendFactorA::FixA => fixed_color(blending.fixed_color_src),
        factor => {
            tracing::error!("Unsupported blend factor: {:?}", factor);
            BlendFactor::Src1Alpha
        }
    };
    let dst = match blending.dst_factor {
        BlendFactorB::SourceColor => BlendFactor::Src,
        BlendFactorB::InverseSourceColor => BlendFactor::OneMinusSrc,
        BlendFactorB::SourceAlpha => BlendFactor::Src1Alpha,
        BlendFactorB::InverseSourceAlpha => BlendFactor::OneMinusSrc1Alpha,
        BlendFactorB::DestinationAlpha => BlendFactor::DstAlpha,
        BlendFactorB::InverseDestinationAlpha => BlendFactor::OneMinusDstAlpha,
        BlendFactorB::FixB => fixed_color(blending.fixed_color_dst),
        factor => {
            tracing::error!("Unsupported blend factor: {:?}", factor);
            BlendFactor::OneMinusSrc1Alpha
        }
    };

    let (src, dst, op) = match blending.equation {
        BlendEquation::Add => (src, dst, BlendOperation::Add),
        BlendEquation::Subtract => (src, dst, BlendOperation::Subtract),
        BlendEquation::ReverseSubtract => (src, dst, BlendOperation::ReverseSubtract),
        BlendEquation::Min => (BlendFactor::One, BlendFactor::One, BlendOperation::Min),
        BlendEquation::Max => (BlendFactor::One, BlendFactor::One, BlendOperation::Max),
        equation => {
            tracing::error!("Unsupported blend equation: {:?}", equation);
            (BlendFactor::One, BlendFactor::One, BlendOperation::Max)
        }
    };

    let [r, g, b] = if src == BlendFactor::Constant {
        blending.fixed_color_src
    } else {
        blending.fixed_color_dst
    };
    let constant = wgpu::Color {
        r: r as f64 / 255.0,
        g: g as f64 / 255.0,
        b: b as f64 / 255.0,
        a: 1.0,
    };

    let state = wgpu::BlendState {
        color: wgpu::BlendComponent {
            src_factor: src,
            dst_factor: dst,
            operation: op,
        },
        alpha,
    };
    (state, constant)
}

pub(crate) fn stencil_alpha(
    stencil: &StencilTestState,
    framebuffer_format: ColorFormat,
) -> (wgpu::BlendComponent, f32) {
    let keep = (BlendFactor::Zero, BlendFactor::One, BlendOperation::Add);
    let stencil_bits = framebuffer_format.stencil_bits();

    let ((src_factor, dst_factor, operation), value) = if !stencil.enabled || stencil_bits == 0 {
        (keep, 0.0)
    } else {
        let max = ((1u32 << stencil_bits) - 1) as f32;
        match stencil.depth_pass_operation {
            StencilOperation::Keep => (keep, 0.0),
            StencilOperation::Zero => (
                (BlendFactor::Zero, BlendFactor::Zero, BlendOperation::Add),
                0.0,
            ),
            StencilOperation::Replace => (
                (BlendFactor::One, BlendFactor::Zero, BlendOperation::Add),
                (stencil.reference >> (8 - stencil_bits)) as f32 / max,
            ),
            StencilOperation::Increment => (
                (BlendFactor::One, BlendFactor::One, BlendOperation::Add),
                1.0 / max,
            ),
            StencilOperation::Decrement => (
                (
                    BlendFactor::One,
                    BlendFactor::One,
                    BlendOperation::ReverseSubtract,
                ),
                1.0 / max,
            ),
            StencilOperation::Invert => (
                (BlendFactor::One, BlendFactor::One, BlendOperation::Subtract),
                1.0,
            ),
            operation => {
                tracing::error!("Unsupported stencil operation: {:?}", operation);
                (keep, 0.0)
            }
        }
    };

    let component = wgpu::BlendComponent {
        src_factor,
        dst_factor,
        operation,
    };
    (component, value)
}
