use psp_core::ge::render::{BlendEquation, BlendFactorA, BlendFactorB, BlendingState};
use wgpu::{BlendFactor, BlendOperation};

pub fn blend_state(blending: &BlendingState) -> (wgpu::BlendState, wgpu::Color) {
    if !blending.enabled {
        return (wgpu::BlendState::REPLACE, wgpu::Color::BLACK);
    }

    let fixed_color = |color: [u8; 3]| match color {
        [0xFF, 0xFF, 0xFF] => BlendFactor::One,
        [0x00, 0x00, 0x00] => BlendFactor::Zero,
        _ => BlendFactor::Constant,
    };

    let src = match blending.src_factor {
        BlendFactorA::DestinationColor => BlendFactor::Dst,
        BlendFactorA::InverseDestinationColor => BlendFactor::OneMinusDst,
        BlendFactorA::SourceAlpha => BlendFactor::SrcAlpha,
        BlendFactorA::InverseSourceAlpha => BlendFactor::OneMinusSrcAlpha,
        BlendFactorA::DestinationAlpha => BlendFactor::DstAlpha,
        BlendFactorA::InverseDestinationAlpha => BlendFactor::OneMinusDstAlpha,
        BlendFactorA::FixA => fixed_color(blending.fixed_color_src),
        factor => {
            tracing::error!("Unsupported blend factor: {:?}", factor);
            BlendFactor::SrcAlpha
        }
    };
    let dst = match blending.dst_factor {
        BlendFactorB::SourceColor => BlendFactor::Src,
        BlendFactorB::InverseSourceColor => BlendFactor::OneMinusSrc,
        BlendFactorB::SourceAlpha => BlendFactor::SrcAlpha,
        BlendFactorB::InverseSourceAlpha => BlendFactor::OneMinusSrcAlpha,
        BlendFactorB::DestinationAlpha => BlendFactor::DstAlpha,
        BlendFactorB::InverseDestinationAlpha => BlendFactor::OneMinusDstAlpha,
        BlendFactorB::FixB => fixed_color(blending.fixed_color_dst),
        factor => {
            tracing::error!("Unsupported blend factor: {:?}", factor);
            BlendFactor::OneMinusSrcAlpha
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
        alpha: wgpu::BlendComponent {
            src_factor: BlendFactor::Zero,
            dst_factor: BlendFactor::One,
            operation: BlendOperation::Add,
        },
    };
    (state, constant)
}
