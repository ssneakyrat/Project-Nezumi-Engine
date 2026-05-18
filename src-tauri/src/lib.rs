mod engine_state;
mod wgpu_state;

use std::sync::{Arc, Mutex};
use engine_state::{EngineSharedState, EngineMetrics, EngineInputState};
use wgpu_state::start_engine_thread;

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
    rotation_x: f32,
    rotation_y: f32,
    rotation_z: f32,
    zoom: f32,
    is_playing: bool,
    target_fps_cap: u32,
    state: tauri::State<'_, Arc<Mutex<EngineSharedState>>>,
) -> Result<(), String> {
    let mut guard = state.lock().unwrap();
    guard.input_state = EngineInputState {
        rotation_x,
        rotation_y,
        rotation_z,
        zoom,
        is_playing,
        target_fps_cap,
    };
    Ok(())
}

#[tauri::command]
fn get_engine_metrics(state: tauri::State<'_, Arc<Mutex<EngineSharedState>>>) -> Result<EngineMetrics, String> {
    let guard = state.lock().unwrap();
    Ok(EngineMetrics {
        engine_fps: guard.engine_fps,
        frame_number: guard.frame_number,
        render_latency_ms: guard.last_render_time_ms,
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
            get_engine_metrics
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
