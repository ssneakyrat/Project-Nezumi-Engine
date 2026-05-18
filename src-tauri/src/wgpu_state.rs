use wgpu::util::DeviceExt;
use std::borrow::Cow;
use std::sync::{Arc, Mutex};
use std::time::Instant;
use crate::engine_state::EngineSharedState;

#[repr(C)]
#[derive(Copy, Clone, Debug, bytemuck::Pod, bytemuck::Zeroable)]
struct Vertex {
    position: [f32; 3],
    color: [f32; 3],
}

impl Vertex {
    fn desc() -> wgpu::VertexBufferLayout<'static> {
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
            ],
        }
    }
}

const VERTICES: &[Vertex] = &[
    Vertex { position: [-1.0, -1.0,  1.0], color: [0.1, 0.2, 0.9] }, // Blue
    Vertex { position: [ 1.0, -1.0,  1.0], color: [0.9, 0.2, 0.1] }, // Red
    Vertex { position: [ 1.0,  1.0,  1.0], color: [0.9, 0.9, 0.1] }, // Yellow
    Vertex { position: [-1.0,  1.0,  1.0], color: [0.1, 0.9, 0.2] }, // Green
    Vertex { position: [-1.0, -1.0, -1.0], color: [0.6, 0.1, 0.9] }, // Purple
    Vertex { position: [ 1.0, -1.0, -1.0], color: [0.9, 0.1, 0.6] }, // Pink
    Vertex { position: [ 1.0,  1.0, -1.0], color: [0.1, 0.9, 0.9] }, // Cyan
    Vertex { position: [-1.0,  1.0, -1.0], color: [1.0, 1.0, 1.0] }, // White
];

const INDICES: &[u16] = &[
    0, 1, 2, 2, 3, 0, // Front
    1, 5, 6, 6, 2, 1, // Right
    7, 6, 5, 5, 4, 7, // Back
    4, 0, 3, 3, 7, 4, // Left
    3, 2, 6, 6, 7, 3, // Top
    4, 5, 1, 1, 0, 4, // Bottom
];

const WGSL_SHADER: &str = r#"
struct Uniforms {
    mvp: mat4x4<f32>,
};

@group(0) @binding(0)
var<uniform> uniforms: Uniforms;

struct VertexInput {
    @location(0) position: vec3<f32>,
    @location(1) color: vec3<f32>,
};

struct VertexOutput {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) color: vec3<f32>,
};

@vertex
fn vs_main(model: VertexInput) -> VertexOutput {
    var out: VertexOutput;
    out.clip_position = uniforms.mvp * vec4<f32>(model.position, 1.0);
    out.color = model.color;
    return out;
}

@fragment
fn fs_main(in: VertexOutput) -> @location(0) vec4<f32> {
    return vec4<f32>(in.color, 1.0);
}
"#;

pub struct WgpuState {
    surface: wgpu::Surface<'static>,
    device: wgpu::Device,
    queue: wgpu::Queue,
    config: wgpu::SurfaceConfiguration,
    render_pipeline: wgpu::RenderPipeline,
    vertex_buffer: wgpu::Buffer,
    index_buffer: wgpu::Buffer,
    uniform_buffer: wgpu::Buffer,
    bind_group: wgpu::BindGroup,
    depth_texture: wgpu::Texture,
    present_modes: Vec<wgpu::PresentMode>,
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

        let vertex_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Vertex Buffer"),
            contents: bytemuck::cast_slice(VERTICES),
            usage: wgpu::BufferUsages::VERTEX,
        });

        let index_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Index Buffer"),
            contents: bytemuck::cast_slice(INDICES),
            usage: wgpu::BufferUsages::INDEX,
        });

        let initial_mvp = glam::Mat4::IDENTITY;
        let uniform_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Uniform Buffer"),
            contents: bytemuck::cast_slice(initial_mvp.as_ref()),
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        });

        let bind_group_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
            label: Some("bind_group_layout"),
        });

        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            layout: &bind_group_layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: uniform_buffer.as_entire_binding(),
            }],
            label: Some("bind_group"),
        });

        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("Render Pipeline Layout"),
            bind_group_layouts: &[&bind_group_layout],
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

        Self {
            surface,
            device,
            queue,
            config,
            render_pipeline,
            vertex_buffer,
            index_buffer,
            uniform_buffer,
            bind_group,
            depth_texture,
            present_modes: caps.present_modes,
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

    pub fn render(&mut self, camera_pos: glam::Vec3, camera_yaw: f32, camera_pitch: f32, rotation_x: f32, rotation_y: f32) {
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
        let rot_x = glam::Mat4::from_rotation_x(rotation_x.to_radians());
        let rot_y = glam::Mat4::from_rotation_y(rotation_y.to_radians());
        let model = rot_x * rot_y;
        let mvp = proj * view * model;

        self.queue.write_buffer(&self.uniform_buffer, 0, bytemuck::cast_slice(mvp.as_ref()));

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
            render_pass.set_bind_group(0, &self.bind_group, &[]);
            render_pass.set_vertex_buffer(0, self.vertex_buffer.slice(..));
            render_pass.set_index_buffer(self.index_buffer.slice(..), wgpu::IndexFormat::Uint16);
            render_pass.draw_indexed(0..INDICES.len() as u32, 0, 0..1);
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
        let mut last_sim_time = Instant::now();

        let mut current_vsync = true; // VSync ON by default

        let mut camera_pos = glam::Vec3::new(0.0, 0.0, 3.5);
        let mut camera_yaw = -90.0f32.to_radians(); // looking along -Z
        let mut camera_pitch = 0.0f32.to_radians();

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

            let (input_state, camera_delta, target_fps_cap) = {
                let mut guard = shared_state.lock().unwrap();
                let state = guard.input_state;
                let delta = guard.camera_delta;
                // Reset deltas so they are only consumed once per input event
                guard.camera_delta = crate::engine_state::CameraDelta::default();
                (state, delta, state.target_fps_cap)
            };

            if input_state.vsync != current_vsync {
                current_vsync = input_state.vsync;
                wgpu_state.set_vsync(current_vsync);
            }

            // 1. Process rotation (Hold Left Click)
            if input_state.mouse_left {
                let rot_speed = 0.005; // radians per pixel
                camera_yaw += camera_delta.delta_x * rot_speed;
                camera_pitch -= camera_delta.delta_y * rot_speed;
                // Clamp pitch to avoid flipping
                let max_pitch = 89.0f32.to_radians();
                camera_pitch = camera_pitch.clamp(-max_pitch, max_pitch);
            }

            // Calculate camera directional vectors
            let forward = glam::Vec3::new(
                camera_yaw.cos() * camera_pitch.cos(),
                camera_pitch.sin(),
                camera_yaw.sin() * camera_pitch.cos(),
            ).normalize();

            let right = forward.cross(glam::Vec3::Y).normalize();
            let up = right.cross(forward).normalize();

            // 2. Process translation (Hold Middle Click)
            if input_state.mouse_middle {
                let pan_speed = 0.005; // world units per pixel
                camera_pos += (-right * camera_delta.delta_x + up * camera_delta.delta_y) * pan_speed;
            }

            // 3. Process zoom (Mouse Scroll)
            if camera_delta.scroll_delta != 0.0 {
                let zoom_speed = 0.002;
                camera_pos += forward * (-camera_delta.scroll_delta * zoom_speed);
            }

            // 4. Process WSAD movement
            let move_speed = 5.0; // world units per second
            let mut move_dir = glam::Vec3::ZERO;
            if input_state.key_w { move_dir += forward; }
            if input_state.key_s { move_dir -= forward; }
            if input_state.key_d { move_dir += right; }
            if input_state.key_a { move_dir -= right; }

            if move_dir != glam::Vec3::ZERO {
                camera_pos += move_dir.normalize() * move_speed * dt;
            }

            // Hardcoded cube rotation simulation
            sim_rotation_y = (sim_rotation_y + 90.0 * dt) % 360.0;
            sim_rotation_x = (sim_rotation_x + 45.0 * dt) % 360.0;

            wgpu_state.render(camera_pos, camera_yaw, camera_pitch, sim_rotation_x, sim_rotation_y);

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
