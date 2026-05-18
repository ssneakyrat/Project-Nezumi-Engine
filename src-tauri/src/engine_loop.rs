use std::sync::{Arc, Mutex};
use std::time::Instant;
use crate::engine_state::EngineSharedState;
use crate::wgpu_state::WgpuState;
use crate::camera::Camera;

pub fn start_engine_thread(shared_state: Arc<Mutex<EngineSharedState>>, window: Arc<tauri::WebviewWindow>) {
    std::thread::spawn(move || {
        let mut wgpu_state = WgpuState::new(window.clone());
        let mut camera = Camera::new();

        let mut last_fps_time = Instant::now();
        let mut frame_count = 0;
        let mut sim_rotation_x = 15.0f32;
        let mut sim_rotation_y = 45.0f32;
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

            let (input_state, camera_delta, target_fps_cap) = {
                let mut guard = shared_state.lock().unwrap();
                let state = guard.input_state;
                let delta = guard.camera_delta;
                guard.camera_delta = crate::engine_state::CameraDelta::default();
                (state, delta, state.target_fps_cap)
            };

            if input_state.vsync != current_vsync {
                current_vsync = input_state.vsync;
                wgpu_state.set_vsync(current_vsync);
            }

            camera.update(&input_state, &camera_delta, dt);

            sim_rotation_y = (sim_rotation_y + 90.0 * dt) % 360.0;
            sim_rotation_x = (sim_rotation_x + 45.0 * dt) % 360.0;

            wgpu_state.render(&camera, sim_rotation_x, sim_rotation_y, total_sim_time);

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
