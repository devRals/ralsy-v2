use std::time::Duration;

pub use rals_math::camera::*;
use rals_math::vectors::Vector3;
use winit::{dpi::PhysicalSize, keyboard::KeyCode};

pub struct CameraController {
    speed: f32,
    is_forward_pressed: bool,
    is_backward_pressed: bool,
    is_left_pressed: bool,
    is_right_pressed: bool,
    is_up_pressed: bool,
    is_down_pressed: bool,
    is_right_arrow_pressed: bool,
    is_left_arrow_pressed: bool,
    rotate_horizontal: f32,
    rotate_vertical: f32,
    sensitivity: f32,
}

impl CameraController {
    pub fn new(speed: f32, sensitivity: f32) -> Self {
        Self {
            speed,
            is_forward_pressed: false,
            is_backward_pressed: false,
            is_left_pressed: false,
            is_right_pressed: false,
            is_right_arrow_pressed: false,
            is_left_arrow_pressed: false,
            is_up_pressed: false,
            is_down_pressed: false,

            rotate_horizontal: 0.0,
            rotate_vertical: 0.0,
            sensitivity,
        }
    }

    pub fn handle_key(&mut self, code: KeyCode, is_pressed: bool) -> bool {
        match code {
            KeyCode::KeyW => {
                self.is_forward_pressed = is_pressed;
                true
            }
            KeyCode::KeyA => {
                self.is_left_pressed = is_pressed;
                true
            }
            KeyCode::KeyS => {
                self.is_backward_pressed = is_pressed;
                true
            }
            KeyCode::KeyD => {
                self.is_right_pressed = is_pressed;
                true
            }
            KeyCode::ArrowRight => {
                self.is_right_arrow_pressed = is_pressed;
                true
            }
            KeyCode::ArrowLeft => {
                self.is_left_arrow_pressed = is_pressed;
                true
            }
            KeyCode::Space => {
                self.is_up_pressed = is_pressed;
                true
            }
            KeyCode::ShiftLeft => {
                self.is_down_pressed = is_pressed;
                true
            }
            _ => false,
        }
    }

    pub fn resize(&self, cam: &mut PerspectiveCamera<f32>, dim: PhysicalSize<f32>) {
        cam.aspect = dim.width / dim.height
    }

    pub fn update_mouse(&mut self, mouse_dx: f32, mouse_dy: f32) {
        self.rotate_horizontal = mouse_dx;
        self.rotate_vertical = mouse_dy;
    }

    pub fn update_camera(&self, camera: &mut PerspectiveCamera<f32>, dt: Duration) {
        let speed = self.speed * dt.as_secs_f32();

        let sens = self.sensitivity * dt.as_secs_f32();
        let (pitch, yaw) = (
            self.rotate_horizontal.to_radians() * sens,
            self.rotate_vertical.to_radians() * sens,
        );
        camera.transform.rotate_local(Vector3::Y, pitch);
        camera.transform.rotate_local(Vector3::X, yaw);

        if self.is_forward_pressed {
            camera.transform.move_forward(speed);
        }
        if self.is_backward_pressed {
            camera.transform.move_forward(-speed);
        }
        if self.is_right_pressed {
            camera.transform.move_right(speed);
        }
        if self.is_left_pressed {
            camera.transform.move_right(-speed);
        }
        if self.is_right_arrow_pressed {
            camera.transform.rotate_world(Vector3::Z, speed);
        }
        if self.is_left_arrow_pressed {
            camera.transform.rotate_world(Vector3::Z, -speed);
        }

        if self.is_up_pressed {
            camera.transform.move_up(speed);
        }
        if self.is_down_pressed {
            camera.transform.move_up(-speed)
        }
    }
}
