struct Camera { view_projection: mat4x4<f32>, effects: vec4<f32>, pixel_scale:vec4<f32> }
@group(0) @binding(0) var<uniform> camera: Camera;
@group(1) @binding(0) var sprite_image: texture_2d<f32>;
@group(1) @binding(1) var sprite_sampler: sampler;
@group(2) @binding(0) var normal_image: texture_2d<f32>;
@group(2) @binding(1) var normal_sampler: sampler;
struct PointLight {
    path_range:vec4<u32>,
    position_radius: vec4<f32>,
    color: vec4<f32>,
    world_to_local: vec4<f32>,
    freeform: vec4<f32>,
}
struct Lighting {
    ambient_count: vec4<f32>,
    points: array<PointLight, 32>,
    shadow_count: vec4<f32>,
    shadows: array<ShadowShape, 32>,
}
struct ShadowShape { bounds: vec4<f32>, opacity: vec4<f32>, vertices: array<vec4<f32>, 32> }
@group(0) @binding(1) var<uniform> lighting: Lighting;
@group(0) @binding(2) var<storage, read> light_paths: array<vec2<f32>>;

struct VertexOutput {
    @builtin(position) position: vec4<f32>,
    @location(0) uv: vec2<f32>,
    @location(1) color: vec4<f32>,
    @location(2) world_position: vec2<f32>,
    @location(3) lit: f32,
    @location(4) blend_uv: vec3<f32>,
    @location(5) third_uv:vec3<f32>,
    @location(6) @interpolate(flat) light_mask:u32,
    @location(7) @interpolate(flat) shader_user_value:u32,
}
@vertex fn vs_main(@location(0) position: vec3<f32>, @location(1) uv: vec2<f32>, @location(2) color: vec4<f32>, @location(3) lit: f32, @location(4) blend_uv: vec3<f32>, @location(5) third_uv:vec3<f32>, @location(6) light_mask:u32, @location(7) shader_user_value:u32) -> VertexOutput {
    var output: VertexOutput;
    output.position = camera.view_projection * vec4<f32>(position, 1.0);
    if lit < -1.5 {
        let offset = uv * blend_uv.x * camera.pixel_scale.xy * output.position.w;
        output.position += vec4<f32>(offset, 0.0, 0.0);
    }
    output.uv = uv;
    output.color = color;
    output.world_position = position.xy;
    output.lit = lit;
    output.blend_uv = blend_uv;
    output.third_uv=third_uv;
    output.light_mask=light_mask;output.shader_user_value=shader_user_value;
    return output;
}
fn freeform_coverage(i: u32, xy: vec2<f32>) -> f32 {
    let light = lighting.points[i];
    let count = light.path_range.y;
    if light.path_range.z != 0u && (count < 3u || light.freeform.x < 0.0) { return 0.0; }
    if count < 3u { return 1.0; }
    var inside = false;
    var nearest = 1e30;
    let inverse = mat2x2<f32>(light.world_to_local.xy, light.world_to_local.zw);
    var j = count - 1u;
    for (var k = 0u; k < count; k += 1u) {
        let p = light_paths[light.path_range.x + k];
        let q = light_paths[light.path_range.x + j];
        if light.freeform.x > 0.0 {
            let edge = inverse * (q - p);
            let relative = inverse * (xy - p);
            let t = clamp(dot(relative,edge) / max(dot(edge,edge),1e-20),0.0,1.0);
            nearest = min(nearest, length(relative - t * edge));
        }
        if (p.y > xy.y) != (q.y > xy.y) {
            inside = inside != (xy.x < (q.x-p.x)*(xy.y-p.y)/(q.y-p.y)+p.x);
        }
        j = k;
    }
    if inside { return 1.0; }
    if light.freeform.x <= 0.0 || nearest >= light.freeform.x { return 0.0; }
    return 1.0 - nearest / light.freeform.x;
}
fn on_shadow_ray(origin: vec2<f32>, endpoint: vec2<f32>, caster: u32) -> bool {
    let bounds = lighting.shadows[caster].bounds;
    if any(min(origin, endpoint) > bounds.zw) || any(max(origin, endpoint) < bounds.xy) { return false; }
    let delta = endpoint - origin;
    let count = u32(lighting.shadows[caster].opacity.y);
    var previous = lighting.shadows[caster].vertices[count - 1u].xy;
    var start_inside = false;
    var end_inside = false;
    var crosses = false;
    for (var index = 0u; index < count; index += 1u) {
        let current = lighting.shadows[caster].vertices[index].xy;
        let edge = current - previous;
        if (origin.y < previous.y) != (origin.y < current.y) {
            start_inside = start_inside != (origin.x < previous.x + edge.x * (origin.y - previous.y) / edge.y);
        }
        if (endpoint.y < previous.y) != (endpoint.y < current.y) {
            end_inside = end_inside != (endpoint.x < previous.x + edge.x * (endpoint.y - previous.y) / edge.y);
        }
        let determinant = cross2(delta, edge);
        if abs(determinant) > 0.00001 {
            let relative = previous - origin;
            let along_ray = cross2(relative, edge) / determinant;
            let along_edge = cross2(relative, delta) / determinant;
            crosses = crosses || (along_ray > 0.00001 && along_ray < 0.99999 && along_edge >= 0.0 && along_edge <= 1.0);
        }
        previous = current;
    }
    return crosses && !start_inside && !end_inside;
}

fn cross2(a: vec2<f32>, b: vec2<f32>) -> f32 { return a.x * b.y - a.y * b.x; }

fn grade(color: vec4<f32>) -> vec4<f32> {
    let luma = dot(color.rgb, vec3<f32>(0.2126, 0.7152, 0.0722));
    return vec4<f32>(mix(vec3<f32>(luma), color.rgb, camera.effects.y) * camera.effects.x, color.a);
}

// Default material. The renderer replaces this function for Shader Graph assets.
fn sprite_graph(texel: vec4<f32>) -> vec4<f32> { return texel; }

@fragment fn fs_main(input: VertexOutput) -> @location(0) vec4<f32> {
    let texel = textureSample(sprite_image, sprite_sampler, input.uv);
    var blended = texel;
    if input.blend_uv.z + input.third_uv.z > 0.0 {
        let other = textureSampleLevel(sprite_image, sprite_sampler, input.blend_uv.xy, 0.0);
        var third = vec4<f32>(0.0);
        if input.third_uv.z > 0.0 { third=textureSampleLevel(sprite_image,sprite_sampler,input.third_uv.xy,0.0); }
        let weights=vec3<f32>(max(0.0,1.0-input.blend_uv.z-input.third_uv.z),input.blend_uv.z,input.third_uv.z)*vec3<f32>(texel.a,other.a,third.a);
        let alpha=dot(weights,vec3<f32>(1.0));
        blended=vec4<f32>((texel.rgb*weights.x+other.rgb*weights.y+third.rgb*weights.z)/max(alpha,0.00001),alpha);
    }
    let color = sprite_graph(blended) * input.color;
    let detail = textureSample(normal_image, normal_sampler, input.uv);
    let world_dx = dpdx(input.world_position);
    let world_dy = dpdy(input.world_position);
    let uv_dx = dpdx(input.uv);
    let uv_dy = dpdy(input.uv);
    let determinant = cross2(uv_dx, uv_dy);
    let orientation = select(-1.0, 1.0, determinant >= 0.0);
    let tangent = (world_dx * uv_dy.y - world_dy * uv_dx.y) * orientation;
    let bitangent = (world_dx * uv_dy.x - world_dy * uv_dx.x) * orientation;
    let normal_xy = (detail.rg * 2.0 - 1.0);
    let normal_vector = vec3<f32>(tangent / max(length(tangent), 1e-12) * normal_xy.x + bitangent / max(length(bitangent), 1e-12) * normal_xy.y, max(0.001, detail.b * 2.0 - 1.0));
    let normal = normalize(normal_vector);
    let normal_strength = detail.a * select(0.0, 1.0, abs(determinant) > 1e-12);
    if input.lit < -1.5 && dot(input.uv,input.uv)>1.0 {discard;}
    if input.lit < -0.5 {
        if input.color.a < 0.01 { discard; }
        return grade(input.color);
    }
    if color.a < 0.01 { discard; }
    if input.lit < 0.5 || camera.effects.z < 0.5 { return grade(color); }
    var energy = lighting.ambient_count.rgb;
    for (var i = 0u; i < u32(lighting.ambient_count.a); i += 1u) {
        if (input.light_mask & (1u << i)) == 0u {continue;}
        let light = lighting.points[i];
        let coverage=freeform_coverage(i, input.world_position);
        if coverage<=0.0 { continue; }
        if light.color.w>0.5 {energy+=coverage*light.color.rgb;continue;}
        let relative = distance(input.world_position, light.position_radius.xy) / light.position_radius.z;
        var attenuation = 1.0 - smoothstep(0.0, 1.0, relative);
        if light.freeform.x>=0.0 {attenuation=coverage;}
        let light_vector = normalize(vec3<f32>(light.position_radius.xy - input.world_position, light.position_radius.z * 0.4));
        attenuation *= mix(1.0, max(0.0, dot(normal, light_vector)), normal_strength);
        if attenuation > 0.0 {
            for (var caster = 0u; caster < u32(lighting.shadow_count.x); caster += 1u) {
                if on_shadow_ray(light.position_radius.xy, input.world_position, caster) {
                    attenuation *= 1.0 - lighting.shadows[caster].opacity.x;
                }
            }
        }
        energy += light.color.rgb * attenuation;
    }
    return grade(vec4<f32>(color.rgb * energy, color.a));
}
