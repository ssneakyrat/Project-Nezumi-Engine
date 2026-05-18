use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct EngineInputState {
    pub rotation_x: f32,
    pub rotation_y: f32,
    pub rotation_z: f32,
    pub zoom: f32,
    pub is_playing: bool,
    pub target_fps_cap: u32, // 0 means uncapped
}

impl Default for EngineInputState {
    fn default() -> Self {
        Self {
            rotation_x: 15.0,
            rotation_y: 45.0,
            rotation_z: 0.0,
            zoom: 3.5,
            is_playing: true,
            target_fps_cap: 0, // uncapped by default
        }
    }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct EngineMetrics {
    pub engine_fps: u32,
    pub frame_number: u64,
    pub render_latency_ms: f64,
}

pub struct EngineSharedState {
    pub latest_frame: Vec<u8>,
    pub frame_number: u64,
    pub last_render_time_ms: f64,
    pub engine_fps: u32,
    pub input_state: EngineInputState,
    pub is_running: bool,
}

impl EngineSharedState {
    pub fn new() -> Self {
        Self {
            latest_frame: vec![],
            frame_number: 0,
            last_render_time_ms: 0.0,
            engine_fps: 0,
            input_state: EngineInputState::default(),
            is_running: true,
        }
    }
}
