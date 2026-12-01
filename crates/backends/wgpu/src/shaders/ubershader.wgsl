const DISPLAY_WIDTH: u32 = 480;
const DISPLAY_HEIGHT: u32 = 272;

const TEST_NEVER: u32 = 0u;
const TEST_ALWAYS: u32 = 1u;
const TEST_EQUAL: u32 = 2u;
const TEST_NOT_EQUAL: u32 = 3u;
const TEST_LESS: u32 = 4u;
const TEST_LESS_EQUAL: u32 = 5u;
const TEST_GREATER: u32 = 6u;
const TEST_GREATER_EQUAL: u32 = 7u;

struct VertexOutput {
    @builtin(position) position: vec4<f32>,
    @location(0) color: vec4<f32>,
    @location(1) uv: vec2<f32>,
}

struct Uniforms {
    texture_enabled: u32,

    alpha_test_enabled: u32,
    alpha_test_function: u32,
    alpha_test_reference: u32,
    alpha_test_mask: u32,
}

@group(0) @binding(0)
var tex: texture_2d<f32>;
@group(0) @binding(1)
var tex_sampler: sampler;
@group(0) @binding(2)
var<uniform> uniforms: Uniforms;

@vertex
fn vs_main(
    @location(0) position: vec2<f32>,
    @location(1) color: vec4<f32>,
    @location(2) uv: vec2<f32>,
) -> VertexOutput {
    let x = position.x / f32(DISPLAY_WIDTH) * 2.0 - 1.0;
    let y = 1.0 - position.y / f32(DISPLAY_HEIGHT) * 2.0;

    var output: VertexOutput;
    output.position = vec4<f32>(x, y, 0.0, 1.0);
    output.color = color;
    output.uv = uv;

    return output;
}

@fragment
fn fs_main(input: VertexOutput) -> @location(0) vec4<f32> {
    if uniforms.texture_enabled != 0u {
        let uv = input.uv / vec2<f32>(textureDimensions(tex));
        let color = textureSample(tex, tex_sampler, uv) * input.color;

        if uniforms.alpha_test_enabled != 0u && !test_alpha(
                uniforms.alpha_test_function,
                u32(round(color.a * 255.0)) & uniforms.alpha_test_mask,
                uniforms.alpha_test_reference & uniforms.alpha_test_mask,
            ) {
            discard;
        }

        return color;
    }

    return input.color;
}

fn test_alpha(function: u32, value: u32, reference: u32) -> bool {
    switch function {
        case TEST_NEVER:         { return false; }
        case TEST_EQUAL:         { return value == reference; }
        case TEST_NOT_EQUAL:     { return value != reference; }
        case TEST_LESS:          { return value < reference; }
        case TEST_LESS_EQUAL:    { return value <= reference; }
        case TEST_GREATER:       { return value > reference; }
        case TEST_GREATER_EQUAL: { return value >= reference; }
        case TEST_ALWAYS:        { return true; }
        default:                 { return true; }
    }
}
