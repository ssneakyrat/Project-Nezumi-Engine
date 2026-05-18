use crate::engine_state::{EngineInputState, CameraDelta};

pub struct Camera {
    pub pos: glam::Vec3,
    pub yaw: f32,
    pub pitch: f32,
}

impl Camera {
    pub fn new() -> Self {
        Self {
            pos: glam::Vec3::new(0.0, 6.0, 18.0),
            yaw: -90.0f32.to_radians(),
            pitch: -15.0f32.to_radians(),
        }
    }

    pub fn update(&mut self, input_state: &EngineInputState, camera_delta: &CameraDelta, dt: f32) {
        // 1. Process rotation (Hold Left Click)
        if input_state.mouse_left {
            let rot_speed = 0.005;
            self.yaw += camera_delta.delta_x * rot_speed;
            self.pitch -= camera_delta.delta_y * rot_speed;
            let max_pitch = 89.0f32.to_radians();
            self.pitch = self.pitch.clamp(-max_pitch, max_pitch);
        }

        let forward = glam::Vec3::new(
            self.yaw.cos() * self.pitch.cos(),
            self.pitch.sin(),
            self.yaw.sin() * self.pitch.cos(),
        ).normalize();

        let right = forward.cross(glam::Vec3::Y).normalize();
        let up = right.cross(forward).normalize();

        // 2. Process translation (Hold Middle Click)
        if input_state.mouse_middle {
            let pan_speed = 0.005;
            self.pos += (-right * camera_delta.delta_x + up * camera_delta.delta_y) * pan_speed;
        }

        // 3. Process zoom (Mouse Scroll)
        if camera_delta.scroll_delta != 0.0 {
            let zoom_speed = 0.002;
            self.pos += forward * (-camera_delta.scroll_delta * zoom_speed);
        }

        // 4. Process WSAD movement
        let move_speed = 10.0;
        let mut move_dir = glam::Vec3::ZERO;
        if input_state.key_w { move_dir += forward; }
        if input_state.key_s { move_dir -= forward; }
        if input_state.key_d { move_dir += right; }
        if input_state.key_a { move_dir -= right; }

        if move_dir != glam::Vec3::ZERO {
            self.pos += move_dir.normalize() * move_speed * dt;
        }
    }

    pub fn get_view_proj_matrix(&self, aspect: f32) -> glam::Mat4 {
        let proj = glam::Mat4::perspective_rh(45.0_f32.to_radians(), aspect, 0.1, 100.0);
        let forward = glam::Vec3::new(
            self.yaw.cos() * self.pitch.cos(),
            self.pitch.sin(),
            self.yaw.sin() * self.pitch.cos(),
        ).normalize();
        let view = glam::Mat4::look_at_rh(
            self.pos,
            self.pos + forward,
            glam::Vec3::Y,
        );
        proj * view
    }
}
