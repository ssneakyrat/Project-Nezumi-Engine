use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use uuid::Uuid;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct EntityId(pub Uuid);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum MeshType {
    Terrain,
    Cube,
    LightIndicator,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Transform {
    pub pos: [f32; 3],
    pub rot: [f32; 3],
    pub scale: [f32; 3],
}

impl Default for Transform {
    fn default() -> Self {
        Self {
            pos: [0.0, 0.0, 0.0],
            rot: [0.0, 0.0, 0.0],
            scale: [1.0, 1.0, 1.0],
        }
    }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Material {
    pub color: [f32; 4],
    pub is_unlit: bool,
    pub texture_splatting: bool,
}

impl Default for Material {
    fn default() -> Self {
        Self {
            color: [1.0, 1.0, 1.0, 1.0],
            is_unlit: false,
            texture_splatting: false,
        }
    }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct DirectionalLight {
    pub color: [f32; 4],
    pub intensity: f32,
}

impl Default for DirectionalLight {
    fn default() -> Self {
        Self {
            color: [1.0, 0.95, 0.85, 1.0],
            intensity: 1.0,
        }
    }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct MeshRenderer {
    pub mesh_type: MeshType,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Animation {
    pub rot_speed: [f32; 3],
    pub is_paused: bool,
}

impl Default for Animation {
    fn default() -> Self {
        Self {
            rot_speed: [45.0, 90.0, 0.0],
            is_paused: false,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Script {
    pub source: String,
    pub is_active: bool,
}

impl Default for Script {
    fn default() -> Self {
        Self {
            source: "// Write Rhai script here\n// Available: transform, directional_light, dt, total_time\n".to_string(),
            is_active: true,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct TerrainLayers {
    pub layers: Vec<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Entity {
    pub id: EntityId,
    pub name: String,
    pub transform: Option<Transform>,
    pub material: Option<Material>,
    pub directional_light: Option<DirectionalLight>,
    pub mesh_renderer: Option<MeshRenderer>,
    pub animation: Option<Animation>,
    pub script: Option<Script>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub terrain_layers: Option<TerrainLayers>,
}

impl Entity {
    pub fn new(name: String, id: Uuid) -> Self {
        Self {
            id: EntityId(id),
            name,
            transform: Some(Transform::default()),
            material: None,
            directional_light: None,
            mesh_renderer: None,
            animation: None,
            script: None,
            terrain_layers: None,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SceneWorld {
    pub entities: HashMap<Uuid, Entity>,
}

impl SceneWorld {
    pub fn empty() -> Self {
        Self {
            entities: HashMap::new(),
        }
    }

    pub fn default_scene() -> Self {
        let mut world = Self::empty();

        // Spawn Directional Light Indicator
        let light_id = Uuid::new_v4();
        let mut light = Entity::new("Directional Light".to_string(), light_id);
        light.transform = Some(Transform {
            pos: [0.0, 12.0, 18.0],
            rot: [33.7, 0.0, 0.0],
            scale: [0.6, 0.6, 0.6],
        });
        light.material = Some(Material {
            color: [1.0, 0.95, 0.85, 1.0],
            is_unlit: true,
            texture_splatting: false,
        });
        light.directional_light = Some(DirectionalLight {
            color: [1.0, 0.95, 0.85, 1.0],
            intensity: 1.0,
        });
        light.mesh_renderer = Some(MeshRenderer {
            mesh_type: MeshType::LightIndicator,
        });
        world.entities.insert(light_id, light);

        world
    }

    pub fn default_terrain() -> Self {
        let mut world = Self::empty();

        // Spawn Procedural Terrain
        let terrain_id = Uuid::new_v4();
        let mut terrain = Entity::new("Procedural Terrain".to_string(), terrain_id);
        terrain.transform = Some(Transform {
            pos: [0.0, 0.0, 0.0],
            rot: [0.0, 0.0, 0.0],
            scale: [1.0, 1.0, 1.0],
        });
        terrain.material = Some(Material {
            color: [1.0, 1.0, 1.0, 1.0],
            is_unlit: false,
            texture_splatting: true,
        });
        terrain.mesh_renderer = Some(MeshRenderer {
            mesh_type: MeshType::Terrain,
        });
        world.entities.insert(terrain_id, terrain);

        // Spawn Directional Light Indicator
        let light_id = Uuid::new_v4();
        let mut light = Entity::new("Directional Light".to_string(), light_id);
        light.transform = Some(Transform {
            pos: [0.0, 12.0, 18.0],
            rot: [33.7, 0.0, 0.0],
            scale: [0.6, 0.6, 0.6],
        });
        light.material = Some(Material {
            color: [1.0, 0.95, 0.85, 1.0],
            is_unlit: true,
            texture_splatting: false,
        });
        light.directional_light = Some(DirectionalLight {
            color: [1.0, 0.95, 0.85, 1.0],
            intensity: 1.0,
        });
        light.mesh_renderer = Some(MeshRenderer {
            mesh_type: MeshType::LightIndicator,
        });
        world.entities.insert(light_id, light);

        world
    }

    pub fn new() -> Self {
        let mut world = Self {
            entities: HashMap::new(),
        };

        // 1. Spawn Procedural Terrain
        let terrain_id = Uuid::new_v4();
        let mut terrain = Entity::new("Procedural Terrain".to_string(), terrain_id);
        terrain.transform = Some(Transform {
            pos: [0.0, 0.0, 0.0],
            rot: [0.0, 0.0, 0.0],
            scale: [1.0, 1.0, 1.0],
        });
        terrain.material = Some(Material {
            color: [1.0, 1.0, 1.0, 1.0],
            is_unlit: false,
            texture_splatting: true,
        });
        terrain.mesh_renderer = Some(MeshRenderer {
            mesh_type: MeshType::Terrain,
        });
        world.entities.insert(terrain_id, terrain);

        // 2. Spawn Demo Cube
        let cube_id = Uuid::new_v4();
        let mut cube = Entity::new("Demo Cube".to_string(), cube_id);
        cube.transform = Some(Transform {
            pos: [0.0, 4.0, 0.0],
            rot: [15.0, 4.0, 0.0],
            scale: [1.0, 1.0, 1.0],
        });
        cube.material = Some(Material {
            color: [0.9, 0.9, 0.9, 1.0],
            is_unlit: false,
            texture_splatting: false,
        });
        cube.mesh_renderer = Some(MeshRenderer {
            mesh_type: MeshType::Cube,
        });
        cube.animation = Some(Animation {
            rot_speed: [45.0, 90.0, 0.0],
            is_paused: false,
        });
        cube.script = Some(Script {
            source: "// Procedural hover script\ntransform.pos_y = 4.0 + sin(total_time * 3.0) * 1.5;\n".to_string(),
            is_active: true,
        });
        world.entities.insert(cube_id, cube);

        // 3. Spawn Directional Light Indicator
        let light_id = Uuid::new_v4();
        let mut light = Entity::new("Directional Light".to_string(), light_id);
        light.transform = Some(Transform {
            pos: [0.0, 12.0, 18.0], // Initial position
            rot: [33.7, 0.0, 0.0],
            scale: [0.6, 0.6, 0.6],
        });
        light.material = Some(Material {
            color: [1.0, 0.95, 0.85, 1.0],
            is_unlit: true, // Glowing / unlit
            texture_splatting: false,
        });
        light.directional_light = Some(DirectionalLight {
            color: [1.0, 0.95, 0.85, 1.0],
            intensity: 1.0,
        });
        light.mesh_renderer = Some(MeshRenderer {
            mesh_type: MeshType::LightIndicator,
        });
        world.entities.insert(light_id, light);

        world
    }

    pub fn spawn_entity(&mut self, name: String, mesh_type: MeshType) -> Uuid {
        let id = Uuid::new_v4();
        let mut entity = Entity::new(name, id);
        
        match mesh_type {
            MeshType::Cube => {
                entity.transform = Some(Transform {
                    pos: [0.0, 4.0, 0.0],
                    rot: [0.0, 0.0, 0.0],
                    scale: [1.0, 1.0, 1.0],
                });
                entity.material = Some(Material {
                    color: [0.8, 0.2, 0.3, 1.0],
                    is_unlit: false,
                    texture_splatting: false,
                });
                entity.mesh_renderer = Some(MeshRenderer { mesh_type: MeshType::Cube });
                entity.animation = Some(Animation {
                    rot_speed: [30.0, 60.0, 0.0],
                    is_paused: true,
                });
            }
            MeshType::LightIndicator => {
                entity.transform = Some(Transform {
                    pos: [5.0, 10.0, 5.0],
                    rot: [33.7, 0.0, 0.0],
                    scale: [0.4, 0.4, 0.4],
                });
                entity.material = Some(Material {
                    color: [0.3, 0.8, 0.9, 1.0],
                    is_unlit: true,
                    texture_splatting: false,
                });
                entity.directional_light = Some(DirectionalLight {
                    color: [0.3, 0.8, 0.9, 1.0],
                    intensity: 0.8,
                });
                entity.mesh_renderer = Some(MeshRenderer { mesh_type: MeshType::LightIndicator });
            }
            MeshType::Terrain => {}
        }

        self.entities.insert(id, entity);
        id
    }

    pub fn despawn_entity(&mut self, id: Uuid) -> bool {
        self.entities.remove(&id).is_some()
    }
}
