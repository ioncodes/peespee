const DISPLAY_WIDTH: u32 = 480;
const DISPLAY_HEIGHT: u32 = 272;

struct VertexOutput {
    @builtin(position) position: vec4<f32>,
    @location(0) color: vec4<f32>,
}

@vertex
fn vs_main(@location(0) position: vec2<f32>, @location(1) color: vec4<f32>) -> VertexOutput {
    let x = position.x / f32(DISPLAY_WIDTH) * 2.0 - 1.0;
    let y = 1.0 - position.y / f32(DISPLAY_HEIGHT) * 2.0;

    var output: VertexOutput;
    output.position = vec4<f32>(x, y, 0.0, 1.0);
    output.color = color;

    return output;
}

@fragment
fn fs_main(input: VertexOutput) -> @location(0) vec4<f32> {
    return input.color;
}
