use wgpu::util::DeviceExt;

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
pub struct Uniforms {
    pub mvp: [[f32; 4]; 4],
    pub model: [[f32; 4]; 4],
    pub normal_matrix: [[f32; 4]; 4],
    pub light_dir: [f32; 4],
    pub light_color: [f32; 4],
    pub ambient_color: [f32; 4],
    pub is_unlit: [u32; 4],
}

pub const CUBE_VERTICES: &[Vertex] = &[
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

pub const CUBE_INDICES: &[u16] = &[
    0, 1, 2, 2, 3, 0,       // Front
    4, 5, 6, 6, 7, 4,       // Back
    8, 9, 10, 10, 11, 8,    // Top
    12, 13, 14, 14, 15, 12, // Bottom
    16, 17, 18, 18, 19, 16, // Right
    20, 21, 22, 22, 23, 20, // Left
];

pub const LIGHT_VERTICES: &[Vertex] = &[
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

pub const LIGHT_INDICES: &[u16] = &[
    0, 2, 3,
    0, 3, 4,
    0, 4, 5,
    0, 5, 2,
    1, 3, 2,
    1, 4, 3,
    1, 5, 4,
    1, 2, 5,
];

pub struct MeshInstance {
    pub vertex_buffer: wgpu::Buffer,
    pub index_buffer: wgpu::Buffer,
    pub index_count: u32,
    pub uniform_buffer: wgpu::Buffer,
    pub bind_group: wgpu::BindGroup,
}

impl MeshInstance {
    pub fn new(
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
