use std::borrow::Cow;
use std::sync::Arc;
use std::collections::HashMap;
use crate::mesh::{Vertex, Uniforms, MeshInstance, CUBE_VERTICES, CUBE_INDICES, LIGHT_VERTICES, LIGHT_INDICES};
use crate::shader::WGSL_SHADER;
use crate::camera::Camera;
use crate::terrain::TerrainMap;
use crate::ecs::{SceneWorld, MeshType};
use uuid::Uuid;

pub struct WgpuState {
    surface: wgpu::Surface<'static>,
    device: wgpu::Device,
    queue: wgpu::Queue,
    config: wgpu::SurfaceConfiguration,
    render_pipeline: wgpu::RenderPipeline,
    wireframe_pipeline: wgpu::RenderPipeline,
    depth_texture: wgpu::Texture,
    present_modes: Vec<wgpu::PresentMode>,
    bind_group_layout: wgpu::BindGroupLayout,
    terrain_vertices: Vec<Vertex>,
    terrain_indices: Vec<u16>,
    mesh_instances: HashMap<Uuid, MeshInstance>,
    texture_bind_group: wgpu::BindGroup,
    texture_bind_group_layout: wgpu::BindGroupLayout,
    sampler: wgpu::Sampler,
    asset_pack: Option<crate::asset::AssetPack>,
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
                required_features: wgpu::Features::POLYGON_MODE_LINE,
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

        // Initialize with solid white 1x1 placeholder views to avoid loading textures during startup selection screen
        let white_color = [255, 255, 255, 255];
        let deep_water_view = crate::texture::create_solid_color_texture(&device, &queue, white_color, "placeholder_white");
        let shallow_water_view = crate::texture::create_solid_color_texture(&device, &queue, white_color, "placeholder_white");
        let dirt_view = crate::texture::create_solid_color_texture(&device, &queue, white_color, "placeholder_white");
        let grass_view = crate::texture::create_solid_color_texture(&device, &queue, white_color, "placeholder_white");
        let rock_view = crate::texture::create_solid_color_texture(&device, &queue, white_color, "placeholder_white");
        let snow_view = crate::texture::create_solid_color_texture(&device, &queue, white_color, "placeholder_white");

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

        let wireframe_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("Wireframe Pipeline"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: "vs_main",
                buffers: &[Vertex::desc()],
                compilation_options: Default::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: "fs_wireframe",
                targets: &[Some(wgpu::ColorTargetState {
                    format: config.format,
                    blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: Default::default(),
            }),
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleList,
                strip_index_format: None,
                front_face: wgpu::FrontFace::Ccw,
                cull_mode: None,
                unclipped_depth: false,
                polygon_mode: wgpu::PolygonMode::Line,
                conservative: false,
            },
            depth_stencil: Some(wgpu::DepthStencilState {
                format: wgpu::TextureFormat::Depth32Float,
                depth_write_enabled: false,
                depth_compare: wgpu::CompareFunction::LessEqual,
                stencil: wgpu::StencilState::default(),
                bias: wgpu::DepthBiasState {
                    constant: -2,
                    slope_scale: -2.0,
                    clamp: 0.0,
                },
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

        Self {
            surface,
            device,
            queue,
            config,
            render_pipeline,
            wireframe_pipeline,
            depth_texture,
            present_modes: caps.present_modes,
            bind_group_layout,
            terrain_vertices,
            terrain_indices,
            mesh_instances: HashMap::new(),
            texture_bind_group,
            texture_bind_group_layout,
            sampler,
            asset_pack: None,
        }
    }

    pub fn reload_assets<F>(&mut self, world: &SceneWorld, mut on_progress: F) 
    where 
        F: FnMut(&str) 
    {
        let mut pack_path = std::env::current_dir().unwrap();
        if pack_path.ends_with("src-tauri") {
            pack_path.pop();
        }
        let pak_file_path = pack_path.join("assets.pak");
        
        on_progress("Reading asset database index...");
        self.asset_pack = None;
        if pak_file_path.exists() {
            match crate::asset::AssetPack::load(&pak_file_path) {
                Ok(pack) => {
                    println!("Reloaded assets.pak successfully ({} files)", pack.entries_by_path.len());
                    self.asset_pack = Some(pack);
                }
                Err(e) => {
                    eprintln!("Failed to reload assets.pak: {}", e);
                }
            }
        } else {
            println!("No assets.pak found on reload; using loose files.");
        }

        // Find terrain layers in the world
        let mut layers = Vec::new();
        for entity in world.entities.values() {
            if let Some(mr) = &entity.mesh_renderer {
                if mr.mesh_type == MeshType::Terrain {
                    if let Some(tl) = &entity.terrain_layers {
                        layers = tl.layers.clone();
                    }
                    break;
                }
            }
        }

        // Load or create textures for 6 slots
        let mut views = Vec::new();
        for i in 0..6 {
            if i < layers.len() && !layers[i].trim().is_empty() {
                let filename = &layers[i];
                on_progress(&format!("Loading terrain layer {}: {}...", i, filename));
                let view = crate::texture::load_texture_from_pack_or_file(
                    &self.device, 
                    &self.queue, 
                    filename, 
                    &format!("terrain_layer_{}", i), 
                    &self.asset_pack
                );
                views.push(view);
            } else {
                on_progress(&format!("Initializing terrain layer {} as white placeholder...", i));
                let white_view = crate::texture::create_solid_color_texture(
                    &self.device, 
                    &self.queue, 
                    [255, 255, 255, 255], 
                    &format!("placeholder_white_{}", i)
                );
                views.push(white_view);
            }
        }

        self.texture_bind_group = self.device.create_bind_group(&wgpu::BindGroupDescriptor {
            layout: &self.texture_bind_group_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(&views[0]),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(&views[1]),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::TextureView(&views[2]),
                },
                wgpu::BindGroupEntry {
                    binding: 3,
                    resource: wgpu::BindingResource::TextureView(&views[3]),
                },
                wgpu::BindGroupEntry {
                    binding: 4,
                    resource: wgpu::BindingResource::TextureView(&views[4]),
                },
                wgpu::BindGroupEntry {
                    binding: 5,
                    resource: wgpu::BindingResource::TextureView(&views[5]),
                },
                wgpu::BindGroupEntry {
                    binding: 6,
                    resource: wgpu::BindingResource::Sampler(&self.sampler),
                },
            ],
            label: Some("texture_bind_group_reloaded"),
        });
    }

    pub fn unload_assets_to_placeholder(&mut self) {
        self.asset_pack = None;
        let white_color = [255, 255, 255, 255];
        
        let deep_water_view = crate::texture::create_solid_color_texture(&self.device, &self.queue, white_color, "placeholder_white");
        let shallow_water_view = crate::texture::create_solid_color_texture(&self.device, &self.queue, white_color, "placeholder_white");
        let dirt_view = crate::texture::create_solid_color_texture(&self.device, &self.queue, white_color, "placeholder_white");
        let grass_view = crate::texture::create_solid_color_texture(&self.device, &self.queue, white_color, "placeholder_white");
        let rock_view = crate::texture::create_solid_color_texture(&self.device, &self.queue, white_color, "placeholder_white");
        let snow_view = crate::texture::create_solid_color_texture(&self.device, &self.queue, white_color, "placeholder_white");

        self.texture_bind_group = self.device.create_bind_group(&wgpu::BindGroupDescriptor {
            layout: &self.texture_bind_group_layout,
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
                    resource: wgpu::BindingResource::Sampler(&self.sampler),
                },
            ],
            label: Some("texture_bind_group_unloaded"),
        });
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

    pub fn update_scene(
        &mut self,
        camera: &Camera,
        world: &SceneWorld,
        wireframe_color: [f32; 4],
    ) {
        let aspect = self.config.width as f32 / self.config.height as f32;
        let view_proj = camera.get_view_proj_matrix(aspect);

        // 1. Find primary light source
        let mut light_dir = glam::Vec3::new(0.0, 0.5547, -0.832).normalize();
        let mut light_color = [1.0, 0.95, 0.85, 0.0];
        for entity in world.entities.values() {
            if let Some(light) = &entity.directional_light {
                if let Some(tf) = &entity.transform {
                    let rot_x = glam::Mat4::from_rotation_x(tf.rot[0].to_radians());
                    let rot_y = glam::Mat4::from_rotation_y(tf.rot[1].to_radians());
                    let rot_z = glam::Mat4::from_rotation_z(tf.rot[2].to_radians());
                    let rot_mat = rot_x * rot_y * rot_z;
                    // The light mesh arrow points along local +Z (0, 0, 1), representing the direction light travels (D).
                    // In diffuse lighting dot(N, L), L is the vector pointing FROM the surface TO the light source (-D).
                    let arrow_dir = (rot_mat * glam::Vec4::new(0.0, 0.0, 1.0, 0.0)).truncate().normalize();
                    light_dir = -arrow_dir;
                    light_color = light.color;
                    break;
                }
            }
        }
        let ambient_color = [0.15, 0.18, 0.25, 0.0];

        // 2. Spawn missing MeshInstances & prune despawned
        let mut to_spawn = Vec::new();
        for (id, entity) in &world.entities {
            if let Some(mr) = &entity.mesh_renderer {
                if !self.mesh_instances.contains_key(id) {
                    to_spawn.push((*id, mr.mesh_type));
                }
            }
        }
        for (id, mesh_type) in to_spawn {
            let mesh_inst = match mesh_type {
                MeshType::Cube => MeshInstance::new(&self.device, &self.bind_group_layout, CUBE_VERTICES, CUBE_INDICES, "Cube"),
                MeshType::LightIndicator => MeshInstance::new(&self.device, &self.bind_group_layout, LIGHT_VERTICES, LIGHT_INDICES, "Light"),
                MeshType::Terrain => MeshInstance::new(&self.device, &self.bind_group_layout, &self.terrain_vertices, &self.terrain_indices, "Terrain"),
            };
            self.mesh_instances.insert(id, mesh_inst);
        }
        self.mesh_instances.retain(|id, _| world.entities.contains_key(id));

        // Check if terrain has any active layers
        let mut has_terrain_layers = false;
        for entity in world.entities.values() {
            if let Some(mr) = &entity.mesh_renderer {
                if mr.mesh_type == MeshType::Terrain {
                    if let Some(tl) = &entity.terrain_layers {
                        has_terrain_layers = !tl.layers.iter().all(|l| l.trim().is_empty());
                    }
                    break;
                }
            }
        }

        // 3. Update Uniform Buffers
        for (id, entity) in &world.entities {
            if let Some(mesh_inst) = self.mesh_instances.get(id) {
                let tf = entity.transform.unwrap_or_default();
                let mat = entity.material.unwrap_or_default();
                let rot_x = glam::Mat4::from_rotation_x(tf.rot[0].to_radians());
                let rot_y = glam::Mat4::from_rotation_y(tf.rot[1].to_radians());
                let rot_z = glam::Mat4::from_rotation_z(tf.rot[2].to_radians());
                let model = glam::Mat4::from_translation(glam::Vec3::from_array(tf.pos))
                    * rot_x * rot_y * rot_z
                    * glam::Mat4::from_scale(glam::Vec3::from_array(tf.scale));
                let mvp = view_proj * model;

                let is_terrain = entity.mesh_renderer.as_ref().map_or(false, |mr| mr.mesh_type == MeshType::Terrain);
                let is_unlit = if mat.is_unlit {
                    [1, 0, 0, 0]
                } else if mat.texture_splatting && (!is_terrain || has_terrain_layers) {
                    [0, 1, 0, 0]
                } else {
                    [0; 4]
                };

                let uniforms = Uniforms {
                    mvp: mvp.to_cols_array_2d(),
                    model: model.to_cols_array_2d(),
                    normal_matrix: model.inverse().transpose().to_cols_array_2d(),
                    light_dir: [light_dir.x, light_dir.y, light_dir.z, 0.0],
                    light_color,
                    ambient_color,
                    is_unlit,
                    wireframe_color,
                };
                self.queue.write_buffer(&mesh_inst.uniform_buffer, 0, bytemuck::cast_slice(&[uniforms]));
            }
        }
    }

    pub fn regenerate_terrain(&mut self, width: usize, depth: usize, world: &SceneWorld) {
        let terrain_map = TerrainMap::generate_flat(width, depth, 0.6);
        let (vertices, indices) = terrain_map.generate_mesh();
        self.terrain_vertices = vertices;
        self.terrain_indices = indices;

        // Evict existing terrain mesh instances so they will be rebuilt next frame in update_scene
        for (id, entity) in &world.entities {
            if let Some(mr) = &entity.mesh_renderer {
                if mr.mesh_type == MeshType::Terrain {
                    self.mesh_instances.remove(id);
                }
            }
        }
    }

    pub fn render_scene(&mut self, show_wireframe: bool) {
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
            render_pass.set_bind_group(1, &self.texture_bind_group, &[]);

            for mesh_inst in self.mesh_instances.values() {
                render_pass.set_bind_group(0, &mesh_inst.bind_group, &[]);
                render_pass.set_vertex_buffer(0, mesh_inst.vertex_buffer.slice(..));
                render_pass.set_index_buffer(mesh_inst.index_buffer.slice(..), wgpu::IndexFormat::Uint16);
                render_pass.draw_indexed(0..mesh_inst.index_count, 0, 0..1);
            }

            if show_wireframe {
                render_pass.set_pipeline(&self.wireframe_pipeline);
                for mesh_inst in self.mesh_instances.values() {
                    render_pass.set_bind_group(0, &mesh_inst.bind_group, &[]);
                    render_pass.set_vertex_buffer(0, mesh_inst.vertex_buffer.slice(..));
                    render_pass.set_index_buffer(mesh_inst.index_buffer.slice(..), wgpu::IndexFormat::Uint16);
                    render_pass.draw_indexed(0..mesh_inst.index_count, 0, 0..1);
                }
            }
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
