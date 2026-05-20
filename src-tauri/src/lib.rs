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
pub mod asset;

use std::sync::{Arc, Mutex};
use engine_state::{EngineSharedState, EngineMetrics, EngineInputState};
use engine_loop::start_engine_thread;
use ecs::{SceneWorld, MeshType, Transform, Material, DirectionalLight, Animation, Script, TerrainLayers};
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
    wireframe: bool,
    wireframe_color: [f32; 4],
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
        wireframe,
        wireframe_color,
    };
    Ok(())
}

#[tauri::command]
fn generate_flat_terrain(
    width: usize,
    depth: usize,
    state: tauri::State<'_, Arc<Mutex<EngineSharedState>>>,
) -> Result<(), String> {
    let mut guard = state.lock().unwrap();
    guard.regenerate_terrain = Some((width, depth));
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
        terrain_width: guard.terrain_width,
        terrain_depth: guard.terrain_depth,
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
            "terrain_layers" => {
                if let Ok(val) = serde_json::from_value::<TerrainLayers>(data) {
                    entity.terrain_layers = Some(val);
                    guard.reload_assets = true;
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

fn get_workspace_path(workspace_type: &str) -> std::path::PathBuf {
    let root = get_project_root();
    let res_dir = root.join("res");
    if !res_dir.exists() {
        std::fs::create_dir_all(&res_dir).ok();
    }
    res_dir.join(format!("{}_workspace.json", workspace_type))
}

#[tauri::command]
fn load_workspace_scene(
    workspace_type: String,
    state: tauri::State<'_, Arc<Mutex<EngineSharedState>>>,
) -> Result<(), String> {
    let path = get_workspace_path(&workspace_type);
    
    let world = if path.exists() {
        let content = std::fs::read_to_string(&path)
            .map_err(|e| format!("Failed to read workspace file: {}", e))?;
        serde_json::from_str::<SceneWorld>(&content)
            .map_err(|e| format!("Failed to parse workspace JSON: {}", e))?
    } else {
        let default_world = match workspace_type.as_str() {
            "scene" => SceneWorld::default_scene(),
            "terrain" => SceneWorld::default_terrain(),
            _ => SceneWorld::empty(),
        };
        let content = serde_json::to_string_pretty(&default_world)
            .map_err(|e| format!("Failed to serialize default workspace: {}", e))?;
        std::fs::write(&path, content)
            .map_err(|e| format!("Failed to write default workspace file: {}", e))?;
        default_world
    };

    let mut guard = state.lock().unwrap();
    guard.world = world;
    guard.reload_assets = true;
    guard.loading_assets = true;
    guard.asset_loading_stage = "Starting texture load...".to_string();
    Ok(())
}

#[tauri::command]
fn save_workspace_scene(
    workspace_type: String,
    state: tauri::State<'_, Arc<Mutex<EngineSharedState>>>,
) -> Result<(), String> {
    let path = get_workspace_path(&workspace_type);
    let guard = state.lock().unwrap();
    let content = serde_json::to_string_pretty(&guard.world)
        .map_err(|e| format!("Failed to serialize workspace: {}", e))?;
    std::fs::write(&path, content)
        .map_err(|e| format!("Failed to write workspace file: {}", e))?;
    Ok(())
}

#[tauri::command]
fn unload_workspace_scene(
    state: tauri::State<'_, Arc<Mutex<EngineSharedState>>>,
) -> Result<(), String> {
    let mut guard = state.lock().unwrap();
    guard.world.entities.clear();
    guard.unload_assets = true;
    Ok(())
}

#[tauri::command]
fn get_asset_loading_status(
    state: tauri::State<'_, Arc<Mutex<EngineSharedState>>>,
) -> Result<(bool, String), String> {
    let guard = state.lock().unwrap();
    Ok((guard.loading_assets, guard.asset_loading_stage.clone()))
}

fn get_project_root() -> std::path::PathBuf {
    let mut path = std::env::current_dir().unwrap();
    if path.ends_with("src-tauri") {
        path.pop();
    }
    path
}

#[tauri::command]
fn get_pack_status() -> Result<serde_json::Value, String> {
    let root = get_project_root();
    let pak_path = root.join("assets.pak");
    let exists = pak_path.exists();
    
    if exists {
        let metadata = std::fs::metadata(&pak_path).map_err(|e| e.to_string())?;
        let size = metadata.len();
        let modified = metadata.modified()
            .map(|t| t.duration_since(std::time::SystemTime::UNIX_EPOCH).unwrap().as_secs())
            .unwrap_or(0);
            
        let file_count = match asset::AssetPack::load(&pak_path) {
            Ok(pack) => pack.entries_by_path.len() as u32,
            Err(_) => 0,
        };
        
        Ok(serde_json::json!({
            "exists": true,
            "path": pak_path.to_string_lossy(),
            "size_bytes": size,
            "file_count": file_count,
            "last_modified": modified,
        }))
    } else {
        Ok(serde_json::json!({
            "exists": false,
            "path": pak_path.to_string_lossy(),
        }))
    }
}

#[tauri::command]
fn get_assets_in_pack() -> Result<Vec<asset::AssetInfo>, String> {
    let root = get_project_root();
    let pak_path = root.join("assets.pak");
    if !pak_path.exists() {
        return Ok(Vec::new());
    }
    let pack = asset::AssetPack::load(&pak_path)?;
    let mut entries: Vec<asset::AssetInfo> = pack.entries_by_path.values().cloned().collect();
    entries.sort_by(|a, b| a.path.cmp(&b.path));
    Ok(entries)
}

#[tauri::command]
fn get_loose_assets() -> Result<Vec<String>, String> {
    let root = get_project_root();
    let res_dir = root.join("res");
    if !res_dir.exists() {
        return Ok(Vec::new());
    }
    
    let mut files = Vec::new();
    collect_rel_paths(&res_dir, &res_dir, &mut files)?;
    files.sort();
    Ok(files)
}

fn collect_rel_paths(base: &std::path::Path, dir: &std::path::Path, files: &mut Vec<String>) -> Result<(), String> {
    if dir.is_dir() {
        for entry in std::fs::read_dir(dir).map_err(|e| e.to_string())? {
            let entry = entry.map_err(|e| e.to_string())?;
            let path = entry.path();
            if path.is_dir() {
                collect_rel_paths(base, &path, files)?;
            } else {
                let filename = path.file_name().and_then(|s| s.to_str()).unwrap_or("");
                if filename == "assets.json" {
                    continue;
                }
                let rel = path.strip_prefix(base).map_err(|e| e.to_string())?
                    .to_string_lossy().into_owned().replace('\\', "/");
                files.push(rel);
            }
        }
    }
    Ok(())
}

#[tauri::command]
fn pack_assets(state: tauri::State<'_, Arc<Mutex<crate::engine_state::EngineSharedState>>>) -> Result<(), String> {
    let root = get_project_root();
    let res_dir = root.join("res");
    let pak_path = root.join("assets.pak");
    
    if !res_dir.exists() {
        return Err("Source directory 'res' does not exist".to_string());
    }
    
    asset::AssetPack::create(&res_dir, &pak_path)?;
    
    let mut guard = state.lock().unwrap();
    guard.reload_assets = true;
    
    Ok(())
}

#[tauri::command]
fn unpack_assets() -> Result<(), String> {
    let root = get_project_root();
    let pak_path = root.join("assets.pak");
    let res_dir = root.join("res");
    
    if !pak_path.exists() {
        return Err("Package 'assets.pak' does not exist".to_string());
    }
    
    let pack = asset::AssetPack::load(&pak_path)?;
    
    for (rel_path, _entry) in &pack.entries_by_path {
        let dest_path = res_dir.join(rel_path);
        if let Some(parent) = dest_path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        let data = pack.read_asset(rel_path)?;
        std::fs::write(&dest_path, data).map_err(|e| e.to_string())?;
    }
    
    Ok(())
}

#[tauri::command]
fn preview_asset_base64(path: String) -> Result<String, String> {
    let root = get_project_root();
    let pak_path = root.join("assets.pak");
    
    let data = if pak_path.exists() {
        let pack = asset::AssetPack::load(&pak_path)?;
        pack.read_asset(&path)?
    } else {
        let loose_path = root.join("res").join(&path);
        if loose_path.exists() {
            std::fs::read(&loose_path).map_err(|e| e.to_string())?
        } else {
            return Err(format!("Asset not found in pack or loose files: {}", path));
        }
    };
    
    let mime = if path.ends_with(".jpeg") || path.ends_with(".jpg") {
        "image/jpeg"
    } else if path.ends_with(".png") {
        "image/png"
    } else {
        "application/octet-stream"
    };
    
    Ok(format!("data:{};base64,{}", mime, asset::encode_base64(&data)))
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
            unload_workspace_scene,
            save_workspace_scene,
            get_asset_loading_status,
            get_pack_status,
            get_assets_in_pack,
            get_loose_assets,
            pack_assets,
            unpack_assets,
            preview_asset_base64,
            generate_flat_terrain
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
