use std::borrow::Cow;
use std::sync::Arc;
use crate::mesh::{Vertex, Uniforms, MeshInstance, CUBE_VERTICES, CUBE_INDICES, LIGHT_VERTICES, LIGHT_INDICES};
use crate::texture::{get_terrain_texture_path, load_texture};
use crate::shader::WGSL_SHADER;
use crate::camera::Camera;
use crate::terrain::TerrainMap;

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
        camera: &Camera,
        rotation_x: f32,
        rotation_y: f32,
        total_sim_time: f32,
    ) {
        let aspect = self.config.width as f32 / self.config.height as f32;
        let view_proj = camera.get_view_proj_matrix(aspect);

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
