use serde::{Deserialize, Serialize};
use crate::ecs::SceneWorld;

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct EngineInputState {
    pub key_w: bool,
    pub key_s: bool,
    pub key_a: bool,
    pub key_d: bool,
    pub mouse_left: bool,
    pub mouse_middle: bool,
    pub target_fps_cap: u32, // 0 means uncapped
    pub vsync: bool,
    pub wireframe: bool,
    pub wireframe_color: [f32; 4],
}

impl Default for EngineInputState {
    fn default() -> Self {
        Self {
            key_w: false,
            key_s: false,
            key_a: false,
            key_d: false,
            mouse_left: false,
            mouse_middle: false,
            target_fps_cap: 120, // 120 FPS by default
            vsync: true, // VSync ON by default
            wireframe: false,
            wireframe_color: [0.0, 0.0, 0.0, 1.0],
        }
    }
}

#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize)]
pub struct CameraDelta {
    pub delta_x: f32,
    pub delta_y: f32,
    pub scroll_delta: f32,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct EngineMetrics {
    pub engine_fps: u32,
    pub frame_number: u64,
    pub render_latency_ms: f64,
    pub camera_pos: [f32; 3],
    pub resolution: [u32; 2],
    pub terrain_width: u32,
    pub terrain_depth: u32,
}

pub struct EngineSharedState {
    pub frame_number: u64,
    pub last_render_time_ms: f64,
    pub engine_fps: u32,
    pub input_state: EngineInputState,
    pub camera_delta: CameraDelta,
    pub camera_pos: [f32; 3],
    pub resolution: [u32; 2],
    pub is_running: bool,
    pub world: SceneWorld,
    pub reload_assets: bool,
    pub unload_assets: bool,
    pub loading_assets: bool,
    pub asset_loading_stage: String,
    pub terrain_width: u32,
    pub terrain_depth: u32,
    pub regenerate_terrain: Option<(usize, usize)>,
}

impl EngineSharedState {
    pub fn new() -> Self {
        Self {
            frame_number: 0,
            last_render_time_ms: 0.0,
            engine_fps: 0,
            input_state: EngineInputState::default(),
            camera_delta: CameraDelta::default(),
            camera_pos: [0.0, 0.0, 3.5],
            resolution: [1280, 720],
            is_running: true,
            world: SceneWorld { entities: std::collections::HashMap::new() },
            reload_assets: false,
            unload_assets: false,
            loading_assets: false,
            asset_loading_stage: String::new(),
            terrain_width: 50,
            terrain_depth: 50,
            regenerate_terrain: None,
        }
    }
}

