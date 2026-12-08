enable dual_source_blending;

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

const TFUNC_MODULATE: u32 = 0u;
const TFUNC_DECAL: u32 = 1u;
const TFUNC_BLEND: u32 = 2u;
const TFUNC_REPLACE: u32 = 3u;
const TFUNC_ADD: u32 = 4u;

struct VertexOutput {
    @builtin(position) position: vec4<f32>,
    @location(0) color: vec4<f32>,
    @location(1) uv: vec2<f32>,
}

struct FragmentOutput {
    @location(0) @blend_src(0) color: vec4<f32>,
    @location(0) @blend_src(1) blend: vec4<f32>,
}

struct Uniforms {
    texture_enabled: u32,
    texture_function: u32,
    texture_combine_alpha: u32,
    texture_color_doubling: u32,

    environment_color: u32,

    alpha_test_enabled: u32,
    alpha_test_function: u32,
    alpha_test_reference: u32,
    alpha_test_mask: u32,

    stencil_value: f32,
}

@group(0) @binding(0)
var tex: texture_2d<f32>;
@group(0) @binding(1)
var tex_sampler: sampler;
@group(1) @binding(0)
var<uniform> uniforms: Uniforms;

@vertex
fn vs_main(
    @location(0) position: vec4<f32>,
    @location(1) color: vec4<f32>,
    @location(2) uv: vec2<f32>,
) -> VertexOutput {
    let x = (((position.x / f32(DISPLAY_WIDTH)) * 2.0) - 1.0) * position.w;
    let y = (1.0 - ((position.y / f32(DISPLAY_HEIGHT)) * 2.0)) * position.w;
    let z = (position.z / 65535.0) * position.w;

    var output: VertexOutput;
    output.position = vec4<f32>(x, y, z, position.w);
    output.color = color;
    output.uv = uv;

    return output;
}

@fragment
fn fs_main(input: VertexOutput) -> FragmentOutput {
    var color = input.color;

    if uniforms.texture_enabled != 0u {
        let uv = input.uv / vec2<f32>(textureDimensions(tex));
        color = process_tfunc(
                uniforms.texture_function,
                input.color,
                textureSample(tex, tex_sampler, uv),
                uniforms.texture_combine_alpha,
                uniforms.texture_color_doubling != 0u,
                unpack4x8unorm(uniforms.environment_color).rgb,
            );

        if uniforms.alpha_test_enabled != 0u && !test_alpha(
                uniforms.alpha_test_function,
                u32(round(color.a * 255.0)) & uniforms.alpha_test_mask,
                uniforms.alpha_test_reference & uniforms.alpha_test_mask,
            ) {
            discard;
        }
    }

    var output: FragmentOutput;
    output.color = vec4<f32>(color.rgb, uniforms.stencil_value);
    output.blend = vec4<f32>(0.0, 0.0, 0.0, color.a);

    return output;
}

fn process_tfunc(
    function: u32,
    input_color: vec4<f32>,
    texture_color: vec4<f32>,
    texture_combine_alpha: u32,
    texture_color_doubling: bool,
    environment_color: vec3<f32>,
) -> vec4<f32> {
    var result = input_color;

    switch function {
        case TFUNC_MODULATE: { result = vec4<f32>(result.rgb * texture_color.rgb, result.a); }
        case TFUNC_DECAL:    { result = vec4<f32>(mix(result.rgb, texture_color.rgb, texture_color.a), result.a); }
        case TFUNC_BLEND:    { result = vec4<f32>(mix(result.rgb, environment_color, texture_color.rgb), result.a); }
        case TFUNC_REPLACE:  { result = texture_color; }
        case TFUNC_ADD:      { result = vec4<f32>(result.rgb + texture_color.rgb, result.a); }
        default:             { result = texture_color; }
    }

    if texture_combine_alpha != 0u && (function == TFUNC_MODULATE || function == TFUNC_BLEND || function == TFUNC_ADD) {
        result.a = result.a * texture_color.a;
    }

    if texture_color_doubling {
        result = vec4<f32>(result.rgb * 2.0, result.a);
    }

    return result;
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
