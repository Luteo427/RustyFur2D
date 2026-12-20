@group(0) @binding(0) var source_color: texture_2d<f32>;
@group(0) @binding(1) var linear_sampler: sampler;
@group(0) @binding(2) var<uniform> parameters: vec4<f32>;

struct Output {
    @builtin(position) position: vec4<f32>,
    @location(0) uv: vec2<f32>,
}

@vertex fn fullscreen(@builtin(vertex_index) index: u32) -> Output {
    let xy = vec2<f32>(f32((index << 1u) & 2u), f32(index & 2u));
    var output: Output;
    output.position = vec4<f32>(xy * vec2<f32>(2.0, -2.0) + vec2<f32>(-1.0, 1.0), 0.0, 1.0);
    output.uv = xy;
    return output;
}

fn highlight(uv: vec2<f32>) -> vec3<f32> {
    let color = textureSampleLevel(source_color, linear_sampler, uv, 0.0).rgb;
    let brightness = max(color.r, max(color.g, color.b));
    return color * smoothstep(parameters.y, min(parameters.y + 0.15, 1.0001), brightness);
}

@fragment fn composite(input: Output) -> @location(0) vec4<f32> {
    let base = textureSampleLevel(source_color, linear_sampler, input.uv, 0.0);
    let step = parameters.z / vec2<f32>(textureDimensions(source_color));
    var glow = highlight(input.uv) * 2.0;
    for (var spoke = 0u; spoke < 8u; spoke += 1u) {
        let angle = f32(spoke) * 0.785398163;
        let offset = vec2<f32>(cos(angle), sin(angle)) * step;
        glow += highlight(input.uv + offset * 0.5);
        glow += highlight(input.uv + offset) * 0.5;
    }
    return vec4<f32>(base.rgb + glow * (parameters.x / 14.0), base.a);
}
