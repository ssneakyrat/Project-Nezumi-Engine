pub const WGSL_SHADER: &str = r#"
struct Uniforms {
    mvp: mat4x4<f32>,
    model: mat4x4<f32>,
    normal_matrix: mat4x4<f32>,
    light_dir: vec4<f32>,
    light_color: vec4<f32>,
    ambient_color: vec4<f32>,
    is_unlit: vec4<u32>,
    wireframe_color: vec4<f32>,
};

@group(0) @binding(0)
var<uniform> uniforms: Uniforms;

@group(1) @binding(0) var t_deep_water: texture_2d<f32>;
@group(1) @binding(1) var t_shallow_water: texture_2d<f32>;
@group(1) @binding(2) var t_dirt: texture_2d<f32>;
@group(1) @binding(3) var t_grass: texture_2d<f32>;
@group(1) @binding(4) var t_rock: texture_2d<f32>;
@group(1) @binding(5) var t_snow: texture_2d<f32>;
@group(1) @binding(6) var s_sampler: sampler;

struct VertexInput {
    @location(0) position: vec3<f32>,
    @location(1) color: vec3<f32>,
    @location(2) normal: vec3<f32>,
    @location(3) uv: vec2<f32>,
    @location(4) splat_weights_0: vec4<f32>,
    @location(5) splat_weights_1: vec2<f32>,
};

struct VertexOutput {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) color: vec3<f32>,
    @location(1) world_normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
    @location(3) splat_weights_0: vec4<f32>,
    @location(4) splat_weights_1: vec2<f32>,
};

@vertex
fn vs_main(model: VertexInput) -> VertexOutput {
    var out: VertexOutput;
    out.clip_position = uniforms.mvp * vec4<f32>(model.position, 1.0);
    out.color = model.color;
    let world_norm = (uniforms.normal_matrix * vec4<f32>(model.normal, 0.0)).xyz;
    out.world_normal = normalize(world_norm);
    out.uv = model.uv;
    out.splat_weights_0 = model.splat_weights_0;
    out.splat_weights_1 = model.splat_weights_1;
    return out;
}

@fragment
fn fs_main(in: VertexOutput) -> @location(0) vec4<f32> {
    if (uniforms.is_unlit.x != 0u) {
        return vec4<f32>(in.color, 1.0);
    }

    var base_color: vec3<f32> = in.color;
    if (uniforms.is_unlit.y != 0u) {
        let deep_water_color = textureSample(t_deep_water, s_sampler, in.uv).rgb;
        let shallow_water_color = textureSample(t_shallow_water, s_sampler, in.uv).rgb;
        let dirt_color = textureSample(t_dirt, s_sampler, in.uv).rgb;
        let grass_color = textureSample(t_grass, s_sampler, in.uv).rgb;
        let rock_color = textureSample(t_rock, s_sampler, in.uv).rgb;
        let snow_color = textureSample(t_snow, s_sampler, in.uv).rgb;
        
        let textured_color = deep_water_color * in.splat_weights_0.x +
                             shallow_water_color * in.splat_weights_0.y +
                             dirt_color * in.splat_weights_0.z +
                             grass_color * in.splat_weights_0.w +
                             rock_color * in.splat_weights_1.x +
                             snow_color * in.splat_weights_1.y;
        
        let weight_sum = in.splat_weights_0.x + in.splat_weights_0.y + in.splat_weights_0.z + in.splat_weights_0.w + in.splat_weights_1.x + in.splat_weights_1.y;
        base_color = textured_color + in.color * (1.0 - clamp(weight_sum, 0.0, 1.0));
    }

    let norm = normalize(in.world_normal);
    let light_dir = normalize(uniforms.light_dir.xyz);
    
    // Diffuse lighting (Lambertian)
    let diff = max(dot(norm, light_dir), 0.0);
    let diffuse = diff * uniforms.light_color.xyz;
    
    let result = (uniforms.ambient_color.xyz + diffuse) * base_color;
    return vec4<f32>(result, 1.0);
}

@fragment
fn fs_wireframe(in: VertexOutput) -> @location(0) vec4<f32> {
    return uniforms.wireframe_color;
}
"#;
