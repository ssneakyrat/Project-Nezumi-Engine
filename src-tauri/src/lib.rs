mod engine_state;
pub mod ecs;
pub mod mesh;
pub mod texture;
pub mod shader;
pub mod camera;
pub mod wgpu_state;
pub mod engine_loop;
pub mod terrain;
pub mod scripting;

use std::sync::{Arc, Mutex};
use engine_state::{EngineSharedState, EngineMetrics, EngineInputState};
use engine_loop::start_engine_thread;
use ecs::{SceneWorld, MeshType, Transform, Material, DirectionalLight, Animation, Script};
use uuid::Uuid;

// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}

#[tauri::command]
fn get_latest_frame(_state: tauri::State<'_, Arc<Mutex<EngineSharedState>>>) -> Result<tauri::ipc::Response, String> {
    Ok(tauri::ipc::Response::new(vec![]))
}

#[tauri::command]
fn push_input_state(
    key_w: bool,
    key_s: bool,
    key_a: bool,
    key_d: bool,
    mouse_left: bool,
    mouse_middle: bool,
    target_fps_cap: u32,
    vsync: bool,
    state: tauri::State<'_, Arc<Mutex<EngineSharedState>>>,
) -> Result<(), String> {
    let mut guard = state.lock().unwrap();
    guard.input_state = EngineInputState {
        key_w,
        key_s,
        key_a,
        key_d,
        mouse_left,
        mouse_middle,
        target_fps_cap,
        vsync,
    };
    Ok(())
}

#[tauri::command]
fn update_camera_delta(
    delta_x: f32,
    delta_y: f32,
    scroll_delta: f32,
    state: tauri::State<'_, Arc<Mutex<EngineSharedState>>>,
) -> Result<(), String> {
    let mut guard = state.lock().unwrap();
    guard.camera_delta.delta_x += delta_x;
    guard.camera_delta.delta_y += delta_y;
    guard.camera_delta.scroll_delta += scroll_delta;
    Ok(())
}

#[tauri::command]
fn get_engine_metrics(state: tauri::State<'_, Arc<Mutex<EngineSharedState>>>) -> Result<EngineMetrics, String> {
    let guard = state.lock().unwrap();
    Ok(EngineMetrics {
        engine_fps: guard.engine_fps,
        frame_number: guard.frame_number,
        render_latency_ms: guard.last_render_time_ms,
        camera_pos: guard.camera_pos,
        resolution: guard.resolution,
    })
}

#[tauri::command]
fn get_scene_world(state: tauri::State<'_, Arc<Mutex<EngineSharedState>>>) -> Result<SceneWorld, String> {
    let guard = state.lock().unwrap();
    Ok(guard.world.clone())
}

#[tauri::command]
fn update_component(
    id: &str,
    component: &str,
    data: serde_json::Value,
    state: tauri::State<'_, Arc<Mutex<EngineSharedState>>>,
) -> Result<(), String> {
    let uuid = Uuid::parse_str(id).map_err(|e| e.to_string())?;
    let mut guard = state.lock().unwrap();

    if let Some(entity) = guard.world.entities.get_mut(&uuid) {
        match component {
            "transform" => {
                if let Ok(val) = serde_json::from_value::<Transform>(data) {
                    entity.transform = Some(val);
                }
            }
            "material" => {
                if let Ok(val) = serde_json::from_value::<Material>(data) {
                    entity.material = Some(val);
                }
            }
            "directional_light" => {
                if let Ok(val) = serde_json::from_value::<DirectionalLight>(data) {
                    entity.directional_light = Some(val);
                }
            }
            "animation" => {
                if let Ok(val) = serde_json::from_value::<Animation>(data) {
                    entity.animation = Some(val);
                }
            }
            "script" => {
                if let Ok(val) = serde_json::from_value::<Script>(data) {
                    entity.script = Some(val);
                }
            }
            _ => return Err(format!("Unknown component: {}", component)),
        }
    }
    Ok(())
}

#[tauri::command]
fn spawn_entity(
    name: &str,
    mesh_type: &str,
    state: tauri::State<'_, Arc<Mutex<EngineSharedState>>>,
) -> Result<String, String> {
    let mt = match mesh_type {
        "cube" => MeshType::Cube,
        "light" => MeshType::LightIndicator,
        _ => MeshType::Cube,
    };
    let mut guard = state.lock().unwrap();
    let id = guard.world.spawn_entity(name.to_string(), mt);
    Ok(id.to_string())
}

#[tauri::command]
fn despawn_entity(
    id: &str,
    state: tauri::State<'_, Arc<Mutex<EngineSharedState>>>,
) -> Result<bool, String> {
    let uuid = Uuid::parse_str(id).map_err(|e| e.to_string())?;
    let mut guard = state.lock().unwrap();
    Ok(guard.world.despawn_entity(uuid))
}

#[tauri::command]
fn load_workspace_scene(
    state: tauri::State<'_, Arc<Mutex<EngineSharedState>>>,
) -> Result<(), String> {
    let mut guard = state.lock().unwrap();
    guard.world = SceneWorld::new();
    Ok(())
}

#[tauri::command]
fn unload_workspace_scene(
    state: tauri::State<'_, Arc<Mutex<EngineSharedState>>>,
) -> Result<(), String> {
    let mut guard = state.lock().unwrap();
    guard.world.entities.clear();
    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            use tauri::Manager;
            let window = app.get_webview_window("main").unwrap();
            let shared_state = Arc::new(Mutex::new(EngineSharedState::new()));
            start_engine_thread(shared_state.clone(), Arc::new(window));
            app.manage(shared_state);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            greet,
            get_latest_frame,
            push_input_state,
            update_camera_delta,
            get_engine_metrics,
            get_scene_world,
            update_component,
            spawn_entity,
            despawn_entity,
            load_workspace_scene,
            unload_workspace_scene
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
