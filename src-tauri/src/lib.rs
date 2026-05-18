mod engine_state;
pub mod mesh;
pub mod texture;
pub mod shader;
pub mod camera;
pub mod wgpu_state;
pub mod engine_loop;
pub mod terrain;

use std::sync::{Arc, Mutex};
use engine_state::{EngineSharedState, EngineMetrics, EngineInputState};
use engine_loop::start_engine_thread;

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
            get_engine_metrics
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
