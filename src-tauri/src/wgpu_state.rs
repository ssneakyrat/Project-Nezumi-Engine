use wgpu::util::DeviceExt;
use std::borrow::Cow;
use std::sync::{Arc, Mutex};
use std::time::Instant;
use crate::engine_state::EngineSharedState;
use crate::terrain::TerrainMap;

#[repr(C)]
#[derive(Copy, Clone, Debug, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Vertex {
    pub position: [f32; 3],
    pub color: [f32; 3],
    pub normal: [f32; 3],
    pub uv: [f32; 2],
    pub splat_weights_0: [f32; 4],
    pub splat_weights_1: [f32; 2],
}

impl Vertex {
    pub fn desc() -> wgpu::VertexBufferLayout<'static> {
        wgpu::VertexBufferLayout {
            array_stride: std::mem::size_of::<Vertex>() as wgpu::BufferAddress,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &[
                wgpu::VertexAttribute {
                    offset: 0,
                    shader_location: 0,
                    format: wgpu::VertexFormat::Float32x3,
                },
                wgpu::VertexAttribute {
                    offset: std::mem::size_of::<[f32; 3]>() as wgpu::BufferAddress,
                    shader_location: 1,
                    format: wgpu::VertexFormat::Float32x3,
                },
                wgpu::VertexAttribute {
                    offset: (std::mem::size_of::<[f32; 3]>() * 2) as wgpu::BufferAddress,
                    shader_location: 2,
                    format: wgpu::VertexFormat::Float32x3,
                },
                wgpu::VertexAttribute {
                    offset: (std::mem::size_of::<[f32; 3]>() * 3) as wgpu::BufferAddress,
                    shader_location: 3,
                    format: wgpu::VertexFormat::Float32x2,
                },
                wgpu::VertexAttribute {
                    offset: (std::mem::size_of::<[f32; 3]>() * 3 + std::mem::size_of::<[f32; 2]>()) as wgpu::BufferAddress,
                    shader_location: 4,
                    format: wgpu::VertexFormat::Float32x4,
                },
                wgpu::VertexAttribute {
                    offset: (std::mem::size_of::<[f32; 3]>() * 3 + std::mem::size_of::<[f32; 2]>() + std::mem::size_of::<[f32; 4]>()) as wgpu::BufferAddress,
                    shader_location: 5,
                    format: wgpu::VertexFormat::Float32x2,
                },
            ],
        }
    }
}

#[repr(C)]
#[derive(Copy, Clone, Debug, bytemuck::Pod, bytemuck::Zeroable)]
struct Uniforms {
    mvp: [[f32; 4]; 4],
    model: [[f32; 4]; 4],
    normal_matrix: [[f32; 4]; 4],
    light_dir: [f32; 4],
    light_color: [f32; 4],
    ambient_color: [f32; 4],
    is_unlit: [u32; 4],
}

const CUBE_VERTICES: &[Vertex] = &[
    // Front face (normal 0, 0, 1), Blue
    Vertex { position: [-1.0, -1.0,  1.0], color: [0.1, 0.2, 0.9], normal: [0.0, 0.0, 1.0], uv: [0.0, 0.0], splat_weights_0: [0.0, 0.0, 0.0, 0.0], splat_weights_1: [0.0, 0.0] },
    Vertex { position: [ 1.0, -1.0,  1.0], color: [0.1, 0.2, 0.9], normal: [0.0, 0.0, 1.0], uv: [1.0, 0.0], splat_weights_0: [0.0, 0.0, 0.0, 0.0], splat_weights_1: [0.0, 0.0] },
    Vertex { position: [ 1.0,  1.0,  1.0], color: [0.1, 0.2, 0.9], normal: [0.0, 0.0, 1.0], uv: [1.0, 1.0], splat_weights_0: [0.0, 0.0, 0.0, 0.0], splat_weights_1: [0.0, 0.0] },
    Vertex { position: [-1.0,  1.0,  1.0], color: [0.1, 0.2, 0.9], normal: [0.0, 0.0, 1.0], uv: [0.0, 1.0], splat_weights_0: [0.0, 0.0, 0.0, 0.0], splat_weights_1: [0.0, 0.0] },
    // Back face (normal 0, 0, -1), Red
    Vertex { position: [ 1.0, -1.0, -1.0], color: [0.9, 0.2, 0.1], normal: [0.0, 0.0, -1.0], uv: [0.0, 0.0], splat_weights_0: [0.0, 0.0, 0.0, 0.0], splat_weights_1: [0.0, 0.0] },
    Vertex { position: [-1.0, -1.0, -1.0], color: [0.9, 0.2, 0.1], normal: [0.0, 0.0, -1.0], uv: [1.0, 0.0], splat_weights_0: [0.0, 0.0, 0.0, 0.0], splat_weights_1: [0.0, 0.0] },
    Vertex { position: [-1.0,  1.0, -1.0], color: [0.9, 0.2, 0.1], normal: [0.0, 0.0, -1.0], uv: [1.0, 1.0], splat_weights_0: [0.0, 0.0, 0.0, 0.0], splat_weights_1: [0.0, 0.0] },
    Vertex { position: [ 1.0,  1.0, -1.0], color: [0.9, 0.2, 0.1], normal: [0.0, 0.0, -1.0], uv: [0.0, 1.0], splat_weights_0: [0.0, 0.0, 0.0, 0.0], splat_weights_1: [0.0, 0.0] },
    // Top face (normal 0, 1, 0), Yellow
    Vertex { position: [-1.0,  1.0,  1.0], color: [0.9, 0.9, 0.1], normal: [0.0, 1.0, 0.0], uv: [0.0, 0.0], splat_weights_0: [0.0, 0.0, 0.0, 0.0], splat_weights_1: [0.0, 0.0] },
    Vertex { position: [ 1.0,  1.0,  1.0], color: [0.9, 0.9, 0.1], normal: [0.0, 1.0, 0.0], uv: [1.0, 0.0], splat_weights_0: [0.0, 0.0, 0.0, 0.0], splat_weights_1: [0.0, 0.0] },
    Vertex { position: [ 1.0,  1.0, -1.0], color: [0.9, 0.9, 0.1], normal: [0.0, 1.0, 0.0], uv: [1.0, 1.0], splat_weights_0: [0.0, 0.0, 0.0, 0.0], splat_weights_1: [0.0, 0.0] },
    Vertex { position: [-1.0,  1.0, -1.0], color: [0.9, 0.9, 0.1], normal: [0.0, 1.0, 0.0], uv: [0.0, 1.0], splat_weights_0: [0.0, 0.0, 0.0, 0.0], splat_weights_1: [0.0, 0.0] },
    // Bottom face (normal 0, -1, 0), Green
    Vertex { position: [-1.0, -1.0, -1.0], color: [0.1, 0.9, 0.2], normal: [0.0, -1.0, 0.0], uv: [0.0, 0.0], splat_weights_0: [0.0, 0.0, 0.0, 0.0], splat_weights_1: [0.0, 0.0] },
    Vertex { position: [ 1.0, -1.0, -1.0], color: [0.1, 0.9, 0.2], normal: [0.0, -1.0, 0.0], uv: [1.0, 0.0], splat_weights_0: [0.0, 0.0, 0.0, 0.0], splat_weights_1: [0.0, 0.0] },
    Vertex { position: [ 1.0, -1.0,  1.0], color: [0.1, 0.9, 0.2], normal: [0.0, -1.0, 0.0], uv: [1.0, 1.0], splat_weights_0: [0.0, 0.0, 0.0, 0.0], splat_weights_1: [0.0, 0.0] },
    Vertex { position: [-1.0, -1.0,  1.0], color: [0.1, 0.9, 0.2], normal: [0.0, -1.0, 0.0], uv: [0.0, 1.0], splat_weights_0: [0.0, 0.0, 0.0, 0.0], splat_weights_1: [0.0, 0.0] },
    // Right face (normal 1, 0, 0), Purple
    Vertex { position: [ 1.0, -1.0,  1.0], color: [0.6, 0.1, 0.9], normal: [1.0, 0.0, 0.0], uv: [0.0, 0.0], splat_weights_0: [0.0, 0.0, 0.0, 0.0], splat_weights_1: [0.0, 0.0] },
    Vertex { position: [ 1.0, -1.0, -1.0], color: [0.6, 0.1, 0.9], normal: [1.0, 0.0, 0.0], uv: [1.0, 0.0], splat_weights_0: [0.0, 0.0, 0.0, 0.0], splat_weights_1: [0.0, 0.0] },
    Vertex { position: [ 1.0,  1.0, -1.0], color: [0.6, 0.1, 0.9], normal: [1.0, 0.0, 0.0], uv: [1.0, 1.0], splat_weights_0: [0.0, 0.0, 0.0, 0.0], splat_weights_1: [0.0, 0.0] },
    Vertex { position: [ 1.0,  1.0,  1.0], color: [0.6, 0.1, 0.9], normal: [1.0, 0.0, 0.0], uv: [0.0, 1.0], splat_weights_0: [0.0, 0.0, 0.0, 0.0], splat_weights_1: [0.0, 0.0] },
    // Left face (normal -1, 0, 0), Pink
    Vertex { position: [-1.0, -1.0, -1.0], color: [0.9, 0.1, 0.6], normal: [-1.0, 0.0, 0.0], uv: [0.0, 0.0], splat_weights_0: [0.0, 0.0, 0.0, 0.0], splat_weights_1: [0.0, 0.0] },
    Vertex { position: [-1.0, -1.0,  1.0], color: [0.9, 0.1, 0.6], normal: [-1.0, 0.0, 0.0], uv: [1.0, 0.0], splat_weights_0: [0.0, 0.0, 0.0, 0.0], splat_weights_1: [0.0, 0.0] },
    Vertex { position: [-1.0,  1.0,  1.0], color: [0.9, 0.1, 0.6], normal: [-1.0, 0.0, 0.0], uv: [1.0, 1.0], splat_weights_0: [0.0, 0.0, 0.0, 0.0], splat_weights_1: [0.0, 0.0] },
    Vertex { position: [-1.0,  1.0, -1.0], color: [0.9, 0.1, 0.6], normal: [-1.0, 0.0, 0.0], uv: [0.0, 1.0], splat_weights_0: [0.0, 0.0, 0.0, 0.0], splat_weights_1: [0.0, 0.0] },
];

const CUBE_INDICES: &[u16] = &[
    0, 1, 2, 2, 3, 0,       // Front
    4, 5, 6, 6, 7, 4,       // Back
    8, 9, 10, 10, 11, 8,    // Top
    12, 13, 14, 14, 15, 12, // Bottom
    16, 17, 18, 18, 19, 16, // Right
    20, 21, 22, 22, 23, 20, // Left
];

const LIGHT_VERTICES: &[Vertex] = &[
    // Top vertex (0, 1, 0)
    Vertex { position: [ 0.0,  0.5,  0.0], color: [1.0, 1.0, 0.8], normal: [ 0.0,  1.0,  0.0], uv: [0.5, 1.0], splat_weights_0: [0.0, 0.0, 0.0, 0.0], splat_weights_1: [0.0, 0.0] },
    // Bottom vertex (0, -1, 0)
    Vertex { position: [ 0.0, -0.5,  0.0], color: [1.0, 1.0, 0.8], normal: [ 0.0, -1.0,  0.0], uv: [0.5, 0.0], splat_weights_0: [0.0, 0.0, 0.0, 0.0], splat_weights_1: [0.0, 0.0] },
    // Middle 4 vertices
    Vertex { position: [-0.5,  0.0,  0.5], color: [1.0, 1.0, 0.8], normal: [-1.0,  0.0,  1.0], uv: [0.0, 0.5], splat_weights_0: [0.0, 0.0, 0.0, 0.0], splat_weights_1: [0.0, 0.0] },
    Vertex { position: [ 0.5,  0.0,  0.5], color: [1.0, 1.0, 0.8], normal: [ 1.0,  0.0,  1.0], uv: [1.0, 0.5], splat_weights_0: [0.0, 0.0, 0.0, 0.0], splat_weights_1: [0.0, 0.0] },
    Vertex { position: [ 0.5,  0.0, -0.5], color: [1.0, 1.0, 0.8], normal: [ 1.0,  0.0, -1.0], uv: [1.0, 0.5], splat_weights_0: [0.0, 0.0, 0.0, 0.0], splat_weights_1: [0.0, 0.0] },
    Vertex { position: [-0.5,  0.0, -0.5], color: [1.0, 1.0, 0.8], normal: [-1.0,  0.0, -1.0], uv: [0.0, 0.5], splat_weights_0: [0.0, 0.0, 0.0, 0.0], splat_weights_1: [0.0, 0.0] },
];

const LIGHT_INDICES: &[u16] = &[
    0, 2, 3,
    0, 3, 4,
    0, 4, 5,
    0, 5, 2,
    1, 3, 2,
    1, 4, 3,
    1, 5, 4,
    1, 2, 5,
];

const WGSL_SHADER: &str = r#"
struct Uniforms {
    mvp: mat4x4<f32>,
    model: mat4x4<f32>,
    normal_matrix: mat4x4<f32>,
    light_dir: vec4<f32>,
    light_color: vec4<f32>,
    ambient_color: vec4<f32>,
    is_unlit: vec4<u32>,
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
"#;

fn get_terrain_texture_path(filename: &str) -> std::path::PathBuf {
    let mut path = std::env::current_dir().unwrap();
    if path.ends_with("src-tauri") {
        path.pop();
    }
    path.join("res").join("terrain").join(filename)
}

fn load_texture(device: &wgpu::Device, queue: &wgpu::Queue, path: &std::path::Path, label: &str) -> wgpu::TextureView {
    let img = image::open(path).expect(&format!("Failed to load texture: {:?}", path));
    let rgba = img.to_rgba8();
    let dimensions = rgba.dimensions();

    let size = wgpu::Extent3d {
        width: dimensions.0,
        height: dimensions.1,
        depth_or_array_layers: 1,
    };

    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: Some(label),
        size,
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8UnormSrgb,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
    });

    queue.write_texture(
        wgpu::ImageCopyTexture {
            texture: &texture,
            mip_level: 0,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::All,
        },
        &rgba,
        wgpu::ImageDataLayout {
            offset: 0,
            bytes_per_row: Some(4 * dimensions.0),
            rows_per_image: Some(dimensions.1),
        },
        size,
    );

    texture.create_view(&wgpu::TextureViewDescriptor::default())
}

struct MeshInstance {
    vertex_buffer: wgpu::Buffer,
    index_buffer: wgpu::Buffer,
    index_count: u32,
    uniform_buffer: wgpu::Buffer,
    bind_group: wgpu::BindGroup,
}

impl MeshInstance {
    fn new(
        device: &wgpu::Device,
        bind_group_layout: &wgpu::BindGroupLayout,
        vertices: &[Vertex],
        indices: &[u16],
        label: &str,
    ) -> Self {
        let vertex_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some(&format!("{} Vertex Buffer", label)),
            contents: bytemuck::cast_slice(vertices),
            usage: wgpu::BufferUsages::VERTEX,
        });

        let index_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some(&format!("{} Index Buffer", label)),
            contents: bytemuck::cast_slice(indices),
            usage: wgpu::BufferUsages::INDEX,
        });

        let initial_uniforms = Uniforms {
            mvp: glam::Mat4::IDENTITY.to_cols_array_2d(),
            model: glam::Mat4::IDENTITY.to_cols_array_2d(),
            normal_matrix: glam::Mat4::IDENTITY.to_cols_array_2d(),
            light_dir: [0.0, 1.0, 0.0, 0.0],
            light_color: [1.0, 1.0, 1.0, 0.0],
            ambient_color: [0.2, 0.2, 0.2, 0.0],
            is_unlit: [0; 4],
        };

        let uniform_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some(&format!("{} Uniform Buffer", label)),
            contents: bytemuck::cast_slice(&[initial_uniforms]),
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        });

        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            layout: bind_group_layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: uniform_buffer.as_entire_binding(),
            }],
            label: Some(&format!("{} Bind Group", label)),
        });

        Self {
            vertex_buffer,
            index_buffer,
            index_count: indices.len() as u32,
            uniform_buffer,
            bind_group,
        }
    }
}

pub struct WgpuState {
    surface: wgpu::Surface<'static>,
    device: wgpu::Device,
    queue: wgpu::Queue,
    config: wgpu::SurfaceConfiguration,
    render_pipeline: wgpu::RenderPipeline,
    depth_texture: wgpu::Texture,
    present_modes: Vec<wgpu::PresentMode>,
    terrain_mesh: MeshInstance,
    cube_mesh: MeshInstance,
    light_mesh: MeshInstance,
    texture_bind_group: wgpu::BindGroup,
}

impl WgpuState {
    pub fn new(window: Arc<tauri::WebviewWindow>) -> Self {
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
            backends: wgpu::Backends::PRIMARY,
            ..Default::default()
        });

        let surface = instance.create_surface(window.clone()).expect("Failed to create wgpu surface");

        let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::default(),
            force_fallback_adapter: false,
            compatible_surface: Some(&surface),
        }))
        .expect("Failed to find an appropriate wgpu adapter");

        let (device, queue) = pollster::block_on(adapter.request_device(
            &wgpu::DeviceDescriptor {
                required_features: wgpu::Features::empty(),
                required_limits: wgpu::Limits::default(),
                memory_hints: wgpu::MemoryHints::default(),
                label: None,
            },
            None,
        ))
        .expect("Failed to create wgpu device");

        let width = 1280;
        let height = 720;

        let caps = surface.get_capabilities(&adapter);
        let present_mode = wgpu::PresentMode::Fifo; // VSync ON by default

        let config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format: caps.formats[0],
            width,
            height,
            present_mode,
            desired_maximum_frame_latency: 2,
            alpha_mode: caps.alpha_modes[0],
            view_formats: vec![caps.formats[0]],
        };
        surface.configure(&device, &config);

        let depth_texture_desc = wgpu::TextureDescriptor {
            size: wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Depth32Float,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            label: Some("depth_texture"),
            view_formats: &[],
        };
        let depth_texture = device.create_texture(&depth_texture_desc);

        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("Shader"),
            source: wgpu::ShaderSource::Wgsl(Cow::Borrowed(WGSL_SHADER)),
        });

        let bind_group_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX | wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
            label: Some("bind_group_layout"),
        });

        let texture_bind_group_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        multisampled: false,
                        view_dimension: wgpu::TextureViewDimension::D2,
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        multisampled: false,
                        view_dimension: wgpu::TextureViewDimension::D2,
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 2,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        multisampled: false,
                        view_dimension: wgpu::TextureViewDimension::D2,
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 3,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        multisampled: false,
                        view_dimension: wgpu::TextureViewDimension::D2,
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 4,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        multisampled: false,
                        view_dimension: wgpu::TextureViewDimension::D2,
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 5,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        multisampled: false,
                        view_dimension: wgpu::TextureViewDimension::D2,
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 6,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
            ],
            label: Some("texture_bind_group_layout"),
        });

        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            address_mode_u: wgpu::AddressMode::Repeat,
            address_mode_v: wgpu::AddressMode::Repeat,
            address_mode_w: wgpu::AddressMode::Repeat,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            mipmap_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });

        let deep_water_view = load_texture(&device, &queue, &get_terrain_texture_path("deep_water.jpeg"), "deep_water");
        let shallow_water_view = load_texture(&device, &queue, &get_terrain_texture_path("shallow_water.jpeg"), "shallow_water");
        let dirt_view = load_texture(&device, &queue, &get_terrain_texture_path("dirt.jpeg"), "dirt");
        let grass_view = load_texture(&device, &queue, &get_terrain_texture_path("grass.jpeg"), "grass");
        let rock_view = load_texture(&device, &queue, &get_terrain_texture_path("rock.jpeg"), "rock");
        let snow_view = load_texture(&device, &queue, &get_terrain_texture_path("snow.jpeg"), "snow");

        let texture_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            layout: &texture_bind_group_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(&deep_water_view),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(&shallow_water_view),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::TextureView(&dirt_view),
                },
                wgpu::BindGroupEntry {
                    binding: 3,
                    resource: wgpu::BindingResource::TextureView(&grass_view),
                },
                wgpu::BindGroupEntry {
                    binding: 4,
                    resource: wgpu::BindingResource::TextureView(&rock_view),
                },
                wgpu::BindGroupEntry {
                    binding: 5,
                    resource: wgpu::BindingResource::TextureView(&snow_view),
                },
                wgpu::BindGroupEntry {
                    binding: 6,
                    resource: wgpu::BindingResource::Sampler(&sampler),
                },
            ],
            label: Some("texture_bind_group"),
        });

        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("Render Pipeline Layout"),
            bind_group_layouts: &[&bind_group_layout, &texture_bind_group_layout],
            push_constant_ranges: &[],
        });

        let render_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("Render Pipeline"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: "vs_main",
                buffers: &[Vertex::desc()],
                compilation_options: Default::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: "fs_main",
                targets: &[Some(wgpu::ColorTargetState {
                    format: config.format,
                    blend: Some(wgpu::BlendState::REPLACE),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: Default::default(),
            }),
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleList,
                strip_index_format: None,
                front_face: wgpu::FrontFace::Ccw,
                cull_mode: Some(wgpu::Face::Back),
                unclipped_depth: false,
                polygon_mode: wgpu::PolygonMode::Fill,
                conservative: false,
            },
            depth_stencil: Some(wgpu::DepthStencilState {
                format: wgpu::TextureFormat::Depth32Float,
                depth_write_enabled: true,
                depth_compare: wgpu::CompareFunction::Less,
                stencil: wgpu::StencilState::default(),
                bias: wgpu::DepthBiasState::default(),
            }),
            multisample: wgpu::MultisampleState {
                count: 1,
                mask: !0,
                alpha_to_coverage_enabled: false,
            },
            multiview: None,
            cache: None,
        });

        // Generate Terrain Mesh (50x50 grid, 0.6 scale)
        let terrain_map = TerrainMap::generate(50, 50, 0.6);
        let (terrain_vertices, terrain_indices) = terrain_map.generate_mesh();
        let terrain_mesh = MeshInstance::new(&device, &bind_group_layout, &terrain_vertices, &terrain_indices, "Terrain");

        // Generate Cube Mesh
        let cube_mesh = MeshInstance::new(&device, &bind_group_layout, CUBE_VERTICES, CUBE_INDICES, "Cube");

        // Generate Light Indicator Mesh
        let light_mesh = MeshInstance::new(&device, &bind_group_layout, LIGHT_VERTICES, LIGHT_INDICES, "Light Indicator");

        Self {
            surface,
            device,
            queue,
            config,
            render_pipeline,
            depth_texture,
            present_modes: caps.present_modes,
            terrain_mesh,
            cube_mesh,
            light_mesh,
            texture_bind_group,
        }
    }

    pub fn resize(&mut self, width: u32, height: u32) {
        if width > 0 && height > 0 {
            self.config.width = width;
            self.config.height = height;
            self.surface.configure(&self.device, &self.config);

            let depth_texture_desc = wgpu::TextureDescriptor {
                size: wgpu::Extent3d {
                    width,
                    height,
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: wgpu::TextureFormat::Depth32Float,
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
                label: Some("depth_texture"),
                view_formats: &[],
            };
            self.depth_texture = self.device.create_texture(&depth_texture_desc);
        }
    }

    pub fn render(
        &mut self,
        camera_pos: glam::Vec3,
        camera_yaw: f32,
        camera_pitch: f32,
        rotation_x: f32,
        rotation_y: f32,
        total_sim_time: f32,
    ) {
        let aspect = self.config.width as f32 / self.config.height as f32;
        let proj = glam::Mat4::perspective_rh(45.0_f32.to_radians(), aspect, 0.1, 100.0);
        let forward = glam::Vec3::new(
            camera_yaw.cos() * camera_pitch.cos(),
            camera_pitch.sin(),
            camera_yaw.sin() * camera_pitch.cos(),
        ).normalize();
        let view = glam::Mat4::look_at_rh(
            camera_pos,
            camera_pos + forward,
            glam::Vec3::Y,
        );
        let view_proj = proj * view;

        // Orbiting light source simulation
        let light_pos = glam::Vec3::new(
            (total_sim_time * 0.4).cos() * 18.0,
            12.0,
            (total_sim_time * 0.4).sin() * 18.0,
        );
        let light_dir = (-light_pos).normalize();
        let light_color = [1.0, 0.95, 0.85, 0.0];
        let ambient_color = [0.15, 0.18, 0.25, 0.0];

        // 1. Update Terrain Uniforms
        let terrain_model = glam::Mat4::IDENTITY;
        let terrain_mvp = view_proj * terrain_model;
        let terrain_uniforms = Uniforms {
            mvp: terrain_mvp.to_cols_array_2d(),
            model: terrain_model.to_cols_array_2d(),
            normal_matrix: terrain_model.inverse().transpose().to_cols_array_2d(),
            light_dir: [light_dir.x, light_dir.y, light_dir.z, 0.0],
            light_color,
            ambient_color,
            is_unlit: [0, 1, 0, 0], // is_unlit[1] = 1 enables texture splatting
        };
        self.queue.write_buffer(&self.terrain_mesh.uniform_buffer, 0, bytemuck::cast_slice(&[terrain_uniforms]));

        // 2. Update Cube Uniforms (Floating above terrain at y=4.0)
        let rot_x = glam::Mat4::from_rotation_x(rotation_x.to_radians());
        let rot_y = glam::Mat4::from_rotation_y(rotation_y.to_radians());
        let cube_model = glam::Mat4::from_translation(glam::Vec3::new(0.0, 4.0, 0.0)) * rot_x * rot_y;
        let cube_mvp = view_proj * cube_model;
        let cube_uniforms = Uniforms {
            mvp: cube_mvp.to_cols_array_2d(),
            model: cube_model.to_cols_array_2d(),
            normal_matrix: cube_model.inverse().transpose().to_cols_array_2d(),
            light_dir: [light_dir.x, light_dir.y, light_dir.z, 0.0],
            light_color,
            ambient_color,
            is_unlit: [0; 4],
        };
        self.queue.write_buffer(&self.cube_mesh.uniform_buffer, 0, bytemuck::cast_slice(&[cube_uniforms]));

        // 3. Update Light Indicator Uniforms
        let light_model = glam::Mat4::from_translation(light_pos) * glam::Mat4::from_scale(glam::Vec3::splat(0.6));
        let light_mvp = view_proj * light_model;
        let light_uniforms = Uniforms {
            mvp: light_mvp.to_cols_array_2d(),
            model: light_model.to_cols_array_2d(),
            normal_matrix: light_model.inverse().transpose().to_cols_array_2d(),
            light_dir: [light_dir.x, light_dir.y, light_dir.z, 0.0],
            light_color,
            ambient_color,
            is_unlit: [1, 0, 0, 0], // Glowing / unlit
        };
        self.queue.write_buffer(&self.light_mesh.uniform_buffer, 0, bytemuck::cast_slice(&[light_uniforms]));

        let output = match self.surface.get_current_texture() {
            Ok(texture) => texture,
            Err(wgpu::SurfaceError::Outdated) | Err(wgpu::SurfaceError::Lost) => {
                self.surface.configure(&self.device, &self.config);
                return;
            }
            Err(e) => {
                eprintln!("Surface error: {:?}", e);
                return;
            }
        };

        let view = output.texture.create_view(&wgpu::TextureViewDescriptor::default());
        let depth_texture_view = self.depth_texture.create_view(&wgpu::TextureViewDescriptor::default());

        let mut encoder = self.device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("Render Encoder"),
        });

        {
            let mut render_pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("Render Pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color {
                            r: 0.05,
                            g: 0.05,
                            b: 0.08,
                            a: 1.0,
                        }),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &depth_texture_view,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Clear(1.0),
                        store: wgpu::StoreOp::Store,
                    }),
                    stencil_ops: None,
                }),
                timestamp_writes: None,
                occlusion_query_set: None,
            });

            render_pass.set_pipeline(&self.render_pipeline);

            // Set texture bind group at group 1 (shared by all meshes in this pipeline layout)
            render_pass.set_bind_group(1, &self.texture_bind_group, &[]);

            // Draw Terrain
            render_pass.set_bind_group(0, &self.terrain_mesh.bind_group, &[]);
            render_pass.set_vertex_buffer(0, self.terrain_mesh.vertex_buffer.slice(..));
            render_pass.set_index_buffer(self.terrain_mesh.index_buffer.slice(..), wgpu::IndexFormat::Uint16);
            render_pass.draw_indexed(0..self.terrain_mesh.index_count, 0, 0..1);

            // Draw Cube
            render_pass.set_bind_group(0, &self.cube_mesh.bind_group, &[]);
            render_pass.set_vertex_buffer(0, self.cube_mesh.vertex_buffer.slice(..));
            render_pass.set_index_buffer(self.cube_mesh.index_buffer.slice(..), wgpu::IndexFormat::Uint16);
            render_pass.draw_indexed(0..self.cube_mesh.index_count, 0, 0..1);

            // Draw Light Indicator
            render_pass.set_bind_group(0, &self.light_mesh.bind_group, &[]);
            render_pass.set_vertex_buffer(0, self.light_mesh.vertex_buffer.slice(..));
            render_pass.set_index_buffer(self.light_mesh.index_buffer.slice(..), wgpu::IndexFormat::Uint16);
            render_pass.draw_indexed(0..self.light_mesh.index_count, 0, 0..1);
        }

        self.queue.submit(std::iter::once(encoder.finish()));
        output.present();
    }

    pub fn set_vsync(&mut self, vsync: bool) {
        let new_mode = if vsync {
            wgpu::PresentMode::Fifo
        } else if self.present_modes.contains(&wgpu::PresentMode::Immediate) {
            wgpu::PresentMode::Immediate
        } else if self.present_modes.contains(&wgpu::PresentMode::AutoNoVsync) {
            wgpu::PresentMode::AutoNoVsync
        } else {
            wgpu::PresentMode::Fifo
        };

        if self.config.present_mode != new_mode {
            self.config.present_mode = new_mode;
            self.surface.configure(&self.device, &self.config);
        }
    }
}

pub fn start_engine_thread(shared_state: Arc<Mutex<EngineSharedState>>, window: Arc<tauri::WebviewWindow>) {
    std::thread::spawn(move || {
        let mut wgpu_state = WgpuState::new(window.clone());
        let mut last_fps_time = Instant::now();
        let mut frame_count = 0;
        let mut sim_rotation_x = 15.0f32;
        let mut sim_rotation_y = 45.0f32;
        let mut total_sim_time = 0.0f32;
        let mut last_sim_time = Instant::now();

        let mut current_vsync = true; // VSync ON by default

        // Position camera higher and further back to see the terrain and cube beautifully
        let mut camera_pos = glam::Vec3::new(0.0, 6.0, 18.0);
        let mut camera_yaw = -90.0f32.to_radians(); // looking along -Z
        let mut camera_pitch = -15.0f32.to_radians(); // looking slightly down

        let mut current_width = 1280;
        let mut current_height = 720;
        if let Ok(size) = window.inner_size() {
            current_width = size.width;
            current_height = size.height;
            wgpu_state.resize(current_width, current_height);
            shared_state.lock().unwrap().resolution = [current_width, current_height];
        }

        while shared_state.lock().unwrap().is_running {
            if let Ok(size) = window.inner_size() {
                if size.width != current_width || size.height != current_height {
                    current_width = size.width;
                    current_height = size.height;
                    wgpu_state.resize(current_width, current_height);
                    shared_state.lock().unwrap().resolution = [current_width, current_height];
                }
            }

            let start_time = Instant::now();
            let now = Instant::now();
            let dt = now.duration_since(last_sim_time).as_secs_f32();
            last_sim_time = now;
            total_sim_time += dt;

            let (input_state, camera_delta, target_fps_cap) = {
                let mut guard = shared_state.lock().unwrap();
                let state = guard.input_state;
                let delta = guard.camera_delta;
                guard.camera_delta = crate::engine_state::CameraDelta::default();
                (state, delta, state.target_fps_cap)
            };

            if input_state.vsync != current_vsync {
                current_vsync = input_state.vsync;
                wgpu_state.set_vsync(current_vsync);
            }

            // 1. Process rotation (Hold Left Click)
            if input_state.mouse_left {
                let rot_speed = 0.005;
                camera_yaw += camera_delta.delta_x * rot_speed;
                camera_pitch -= camera_delta.delta_y * rot_speed;
                let max_pitch = 89.0f32.to_radians();
                camera_pitch = camera_pitch.clamp(-max_pitch, max_pitch);
            }

            let forward = glam::Vec3::new(
                camera_yaw.cos() * camera_pitch.cos(),
                camera_pitch.sin(),
                camera_yaw.sin() * camera_pitch.cos(),
            ).normalize();

            let right = forward.cross(glam::Vec3::Y).normalize();
            let up = right.cross(forward).normalize();

            // 2. Process translation (Hold Middle Click)
            if input_state.mouse_middle {
                let pan_speed = 0.005;
                camera_pos += (-right * camera_delta.delta_x + up * camera_delta.delta_y) * pan_speed;
            }

            // 3. Process zoom (Mouse Scroll)
            if camera_delta.scroll_delta != 0.0 {
                let zoom_speed = 0.002;
                camera_pos += forward * (-camera_delta.scroll_delta * zoom_speed);
            }

            // 4. Process WSAD movement
            let move_speed = 10.0;
            let mut move_dir = glam::Vec3::ZERO;
            if input_state.key_w { move_dir += forward; }
            if input_state.key_s { move_dir -= forward; }
            if input_state.key_d { move_dir += right; }
            if input_state.key_a { move_dir -= right; }

            if move_dir != glam::Vec3::ZERO {
                camera_pos += move_dir.normalize() * move_speed * dt;
            }

            sim_rotation_y = (sim_rotation_y + 90.0 * dt) % 360.0;
            sim_rotation_x = (sim_rotation_x + 45.0 * dt) % 360.0;

            wgpu_state.render(camera_pos, camera_yaw, camera_pitch, sim_rotation_x, sim_rotation_y, total_sim_time);

            let render_latency = start_time.elapsed().as_secs_f64() * 1000.0;

            frame_count += 1;
            let elapsed_fps = last_fps_time.elapsed();
            let mut current_fps = 0;
            if elapsed_fps.as_secs() >= 1 {
                current_fps = frame_count;
                frame_count = 0;
                last_fps_time = Instant::now();
            }

            {
                let mut guard = shared_state.lock().unwrap();
                guard.frame_number += 1;
                guard.last_render_time_ms = render_latency;
                guard.camera_pos = [camera_pos.x, camera_pos.y, camera_pos.z];
                if current_fps > 0 {
                    guard.engine_fps = current_fps;
                }
            }

            if target_fps_cap > 0 {
                let target_interval = std::time::Duration::from_secs_f64(1.0 / target_fps_cap as f64);
                let elapsed = start_time.elapsed();
                if elapsed < target_interval {
                    std::thread::sleep(target_interval - elapsed);
                }
            }
        }
    });
}
