use std::sync::{Arc, Mutex};
use std::time::Instant;
use std::collections::HashMap;
use crate::engine_state::EngineSharedState;
use crate::wgpu_state::WgpuState;
use crate::camera::Camera;
use crate::scripting::{create_script_engine, compile_script, run_entity_script};

pub fn start_engine_thread(shared_state: Arc<Mutex<EngineSharedState>>, window: Arc<tauri::WebviewWindow>) {
    std::thread::spawn(move || {
        let mut wgpu_state = WgpuState::new(window.clone());
        let mut camera = Camera::new();
        let script_engine = create_script_engine();
        let mut ast_cache = HashMap::new();

        let mut last_fps_time = Instant::now();
        let mut frame_count = 0;
        let mut total_sim_time = 0.0f32;
        let mut last_sim_time = Instant::now();

        let mut current_vsync = true; // VSync ON by default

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
            total_sim_time += dt;

            let (input_state, camera_delta, target_fps_cap, reload_requested, unload_requested, regen_req) = {
                let mut guard = shared_state.lock().unwrap();
                let state = guard.input_state;
                let delta = guard.camera_delta;
                guard.camera_delta = crate::engine_state::CameraDelta::default();

                let reload_req = guard.reload_assets;
                if reload_req {
                    guard.reload_assets = false;
                }
                let unload_req = guard.unload_assets;
                if unload_req {
                    guard.unload_assets = false;
                }
                let regen_req = guard.regenerate_terrain.take();

                // Animate ECS entities & Run Rhai Scripts
                for entity in guard.world.entities.values_mut() {
                    if let Some(anim) = &entity.animation {
                        if !anim.is_paused {
                            if let Some(tf) = &mut entity.transform {
                                tf.rot[0] = (tf.rot[0] + anim.rot_speed[0] * dt) % 360.0;
                                tf.rot[1] = (tf.rot[1] + anim.rot_speed[1] * dt) % 360.0;
                                tf.rot[2] = (tf.rot[2] + anim.rot_speed[2] * dt) % 360.0;
                            }
                        }
                    }



                    if let Some(script) = &entity.script {
                        if script.is_active && !script.source.trim().is_empty() {
                            let uuid = entity.id.0;
                            let needs_compile = match ast_cache.get(&uuid) {
                                Some((cached_src, _)) => cached_src != &script.source,
                                None => true,
                            };

                            if needs_compile {
                                match compile_script(&script_engine, &script.source) {
                                    Ok(ast) => {
                                        ast_cache.insert(uuid, (script.source.clone(), ast));
                                    }
                                    Err(e) => {
                                        eprintln!("Rhai compile error for entity '{}': {}", entity.name, e);
                                    }
                                }
                            }

                            if let Some((_, ast)) = ast_cache.get(&uuid) {
                                run_entity_script(&script_engine, ast, entity, dt, total_sim_time);
                            }
                        }
                    }
                }

                (state, delta, state.target_fps_cap, reload_req, unload_req, regen_req)
            };

            if let Some((w, d)) = regen_req {
                let mut guard = shared_state.lock().unwrap();
                guard.terrain_width = w as u32;
                guard.terrain_depth = d as u32;
                wgpu_state.regenerate_terrain(w, d, &guard.world);
            }

            if reload_requested {
                println!("Engine thread: Reloading asset pack and refreshing textures...");
                let shared_state_clone = shared_state.clone();
                let world_copy = {
                    let guard = shared_state.lock().unwrap();
                    guard.world.clone()
                };
                wgpu_state.reload_assets(&world_copy, move |stage| {
                    let mut guard = shared_state_clone.lock().unwrap();
                    guard.asset_loading_stage = stage.to_string();
                });
                
                let mut guard = shared_state.lock().unwrap();
                guard.loading_assets = false;
                guard.asset_loading_stage = "Ready".to_string();
            }

            if unload_requested {
                println!("Engine thread: Unloading assets and resetting placeholder textures...");
                wgpu_state.unload_assets_to_placeholder();
            }

            if input_state.vsync != current_vsync {
                current_vsync = input_state.vsync;
                wgpu_state.set_vsync(current_vsync);
            }

            camera.update(&input_state, &camera_delta, dt);

            {
                let guard = shared_state.lock().unwrap();
                wgpu_state.update_scene(&camera, &guard.world, guard.input_state.wireframe_color);
            }

            wgpu_state.render_scene(input_state.wireframe);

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
                guard.camera_pos = [camera.pos.x, camera.pos.y, camera.pos.z];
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
