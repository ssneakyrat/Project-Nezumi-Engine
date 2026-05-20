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
    pub wireframe_color: [f32; 4],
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
    // Part 1: Base Plate (z: -0.2 to 0.0, x,y: [-0.4, 0.4])
    // Front face (+Z at z=0.0)
    Vertex { position: [-0.4, -0.4,  0.0], color: [1.0, 1.0, 0.8], normal: [ 0.0,  0.0,  1.0], uv: [0.0, 0.0], splat_weights_0: [0.0; 4], splat_weights_1: [0.0; 2] },
    Vertex { position: [ 0.4, -0.4,  0.0], color: [1.0, 1.0, 0.8], normal: [ 0.0,  0.0,  1.0], uv: [1.0, 0.0], splat_weights_0: [0.0; 4], splat_weights_1: [0.0; 2] },
    Vertex { position: [ 0.4,  0.4,  0.0], color: [1.0, 1.0, 0.8], normal: [ 0.0,  0.0,  1.0], uv: [1.0, 1.0], splat_weights_0: [0.0; 4], splat_weights_1: [0.0; 2] },
    Vertex { position: [-0.4,  0.4,  0.0], color: [1.0, 1.0, 0.8], normal: [ 0.0,  0.0,  1.0], uv: [0.0, 1.0], splat_weights_0: [0.0; 4], splat_weights_1: [0.0; 2] },
    // Back face (-Z at z=-0.2)
    Vertex { position: [-0.4, -0.4, -0.2], color: [1.0, 1.0, 0.8], normal: [ 0.0,  0.0, -1.0], uv: [0.0, 0.0], splat_weights_0: [0.0; 4], splat_weights_1: [0.0; 2] },
    Vertex { position: [ 0.4, -0.4, -0.2], color: [1.0, 1.0, 0.8], normal: [ 0.0,  0.0, -1.0], uv: [1.0, 0.0], splat_weights_0: [0.0; 4], splat_weights_1: [0.0; 2] },
    Vertex { position: [ 0.4,  0.4, -0.2], color: [1.0, 1.0, 0.8], normal: [ 0.0,  0.0, -1.0], uv: [1.0, 1.0], splat_weights_0: [0.0; 4], splat_weights_1: [0.0; 2] },
    Vertex { position: [-0.4,  0.4, -0.2], color: [1.0, 1.0, 0.8], normal: [ 0.0,  0.0, -1.0], uv: [0.0, 1.0], splat_weights_0: [0.0; 4], splat_weights_1: [0.0; 2] },

    // Part 2: Shaft (z: 0.0 to 0.8, x,y: [-0.1, 0.1])
    // Shaft back (z=0.0)
    Vertex { position: [-0.1, -0.1,  0.0], color: [1.0, 1.0, 0.8], normal: [ 0.0,  0.0, -1.0], uv: [0.0, 0.0], splat_weights_0: [0.0; 4], splat_weights_1: [0.0; 2] },
    Vertex { position: [ 0.1, -0.1,  0.0], color: [1.0, 1.0, 0.8], normal: [ 0.0,  0.0, -1.0], uv: [1.0, 0.0], splat_weights_0: [0.0; 4], splat_weights_1: [0.0; 2] },
    Vertex { position: [ 0.1,  0.1,  0.0], color: [1.0, 1.0, 0.8], normal: [ 0.0,  0.0, -1.0], uv: [1.0, 1.0], splat_weights_0: [0.0; 4], splat_weights_1: [0.0; 2] },
    Vertex { position: [-0.1,  0.1,  0.0], color: [1.0, 1.0, 0.8], normal: [ 0.0,  0.0, -1.0], uv: [0.0, 1.0], splat_weights_0: [0.0; 4], splat_weights_1: [0.0; 2] },
    // Shaft front (z=0.8)
    Vertex { position: [-0.1, -0.1,  0.8], color: [1.0, 1.0, 0.8], normal: [ 0.0,  0.0,  1.0], uv: [0.0, 0.0], splat_weights_0: [0.0; 4], splat_weights_1: [0.0; 2] },
    Vertex { position: [ 0.1, -0.1,  0.8], color: [1.0, 1.0, 0.8], normal: [ 0.0,  0.0,  1.0], uv: [1.0, 0.0], splat_weights_0: [0.0; 4], splat_weights_1: [0.0; 2] },
    Vertex { position: [ 0.1,  0.1,  0.8], color: [1.0, 1.0, 0.8], normal: [ 0.0,  0.0,  1.0], uv: [1.0, 1.0], splat_weights_0: [0.0; 4], splat_weights_1: [0.0; 2] },
    Vertex { position: [-0.1,  0.1,  0.8], color: [1.0, 1.0, 0.8], normal: [ 0.0,  0.0,  1.0], uv: [0.0, 1.0], splat_weights_0: [0.0; 4], splat_weights_1: [0.0; 2] },

    // Part 3: Arrowhead (z: 0.8 to 1.5, base x,y: [-0.3, 0.3])
    // Arrowhead base (z=0.8)
    Vertex { position: [-0.3, -0.3,  0.8], color: [1.0, 1.0, 0.8], normal: [ 0.0,  0.0, -1.0], uv: [0.0, 0.0], splat_weights_0: [0.0; 4], splat_weights_1: [0.0; 2] },
    Vertex { position: [ 0.3, -0.3,  0.8], color: [1.0, 1.0, 0.8], normal: [ 0.0,  0.0, -1.0], uv: [1.0, 0.0], splat_weights_0: [0.0; 4], splat_weights_1: [0.0; 2] },
    Vertex { position: [ 0.3,  0.3,  0.8], color: [1.0, 1.0, 0.8], normal: [ 0.0,  0.0, -1.0], uv: [1.0, 1.0], splat_weights_0: [0.0; 4], splat_weights_1: [0.0; 2] },
    Vertex { position: [-0.3,  0.3,  0.8], color: [1.0, 1.0, 0.8], normal: [ 0.0,  0.0, -1.0], uv: [0.0, 1.0], splat_weights_0: [0.0; 4], splat_weights_1: [0.0; 2] },
    // Arrowhead tip (z=1.5)
    Vertex { position: [ 0.0,  0.0,  1.5], color: [1.0, 1.0, 0.8], normal: [ 0.0,  0.0,  1.0], uv: [0.5, 0.5], splat_weights_0: [0.0; 4], splat_weights_1: [0.0; 2] },
];

pub const LIGHT_INDICES: &[u16] = &[
    // Base Plate (6 faces)
    0, 1, 2, 2, 3, 0,       // Front (+Z)
    4, 7, 6, 6, 5, 4,       // Back (-Z)
    3, 2, 6, 6, 7, 3,       // Top (+Y)
    0, 4, 5, 5, 1, 0,       // Bottom (-Y)
    1, 5, 6, 6, 2, 1,       // Right (+X)
    0, 3, 7, 7, 4, 0,       // Left (-X)

    // Shaft (6 faces)
    12, 13, 14, 14, 15, 12, // Front (+Z)
    8, 11, 10, 10, 9, 8,    // Back (-Z)
    15, 14, 10, 10, 11, 15, // Top (+Y)
    12, 8, 9, 9, 13, 12,    // Bottom (-Y)
    13, 9, 10, 10, 14, 13,  // Right (+X)
    12, 15, 11, 11, 8, 12,  // Left (-X)

    // Arrowhead (Base + 4 sides)
    16, 19, 18, 18, 17, 16, // Base (-Z)
    16, 17, 20,             // Bottom (-Y)
    17, 18, 20,             // Right (+X)
    18, 19, 20,             // Top (+Y)
    19, 16, 20,             // Left (-X)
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
            wireframe_color: [0.0, 0.0, 0.0, 1.0],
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
