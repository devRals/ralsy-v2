use rals_math::{
    transform::Transformation,
    vectors::{Vector, Vector3},
};
use ralsy_v2::{
    camera::PerspectiveCamera,
    context::{GraphicsContext, RenderError},
    geometry::shapes::Shape3D,
    graphics::Graphics,
    scene::Scene,
    texture::Texture,
};
use std::{
    collections::HashSet,
    sync::Arc,
    time::{Duration, Instant},
};
use winit::{
    application::ApplicationHandler,
    dpi::PhysicalSize,
    event::{MouseButton, WindowEvent},
    event_loop::EventLoop,
    keyboard::{KeyCode, PhysicalKey},
    window::{Window, WindowAttributes},
};
#[derive(Debug, Clone, Copy, Default)]
pub struct CameraMotion {
    pub right: f32,

    pub up: f32,

    pub forward: f32,

    pub yaw: f32,
    pub pitch: f32,
}

pub struct CameraController {
    pressed_keys: HashSet<KeyCode>,

    speed: f32,
    boost_multiplier: f32,
    sensitivity: f32,

    looking: bool,
    last_cursor_position: Option<(f64, f64)>,
    mouse_delta: (f64, f64),

    current_pitch: f32,
}

impl CameraController {
    pub fn new(speed: f32, sensitivity: f32) -> Self {
        Self {
            pressed_keys: HashSet::new(),

            speed,
            boost_multiplier: 3.0,
            sensitivity,

            looking: false,
            last_cursor_position: None,
            mouse_delta: (0.0, 0.0),

            current_pitch: 0.0,
        }
    }

    pub fn process_event(&mut self, event: &WindowEvent) {
        match event {
            WindowEvent::KeyboardInput { event, .. } => {
                if let PhysicalKey::Code(key) = event.physical_key {
                    if event.state.is_pressed() {
                        self.pressed_keys.insert(key);
                    } else {
                        self.pressed_keys.remove(&key);
                    }
                }
            }

            WindowEvent::MouseInput {
                button: MouseButton::Right,
                state,
                ..
            } => {
                self.looking = state.is_pressed();
                self.last_cursor_position = None;
            }

            WindowEvent::CursorMoved { position, .. } if self.looking => {
                let current = (position.x, position.y);

                if let Some(previous) = self.last_cursor_position {
                    self.mouse_delta.0 += current.0 - previous.0;
                    self.mouse_delta.1 += current.1 - previous.1;
                }

                self.last_cursor_position = Some(current);
            }

            WindowEvent::Focused(false) => {
                self.pressed_keys.clear();
                self.looking = false;
                self.last_cursor_position = None;
            }

            _ => {}
        }
    }

    fn pressed(&self, key: KeyCode) -> bool {
        self.pressed_keys.contains(&key)
    }

    pub fn update(&mut self, dt: Duration) -> CameraMotion {
        let mut right =
            self.pressed(KeyCode::KeyD) as i32 as f32 - self.pressed(KeyCode::KeyA) as i32 as f32;

        let mut up = self.pressed(KeyCode::Space) as i32 as f32
            - self.pressed(KeyCode::ControlLeft) as i32 as f32
            - self.pressed(KeyCode::ControlRight) as i32 as f32;

        let mut forward =
            self.pressed(KeyCode::KeyW) as i32 as f32 - self.pressed(KeyCode::KeyS) as i32 as f32;

        // Normalize movement to prevent faster diagonal movement.
        let length = (right * right + up * up + forward * forward).sqrt();

        if length > 1.0 {
            right /= length;
            up /= length;
            forward /= length;
        }

        let boost = if self.pressed(KeyCode::ShiftLeft) || self.pressed(KeyCode::ShiftRight) {
            self.boost_multiplier
        } else {
            1.0
        };

        let distance = self.speed * boost * dt.as_secs_f32();

        right *= distance;
        up *= distance;
        forward *= distance;

        // Convert mouse movement into angular movement.
        let yaw = self.mouse_delta.0 as f32 * self.sensitivity;
        let requested_pitch = -(self.mouse_delta.1 as f32) * self.sensitivity;

        self.mouse_delta = (0.0, 0.0);

        // Prevent the camera from flipping upside down.
        let old_pitch = self.current_pitch;

        self.current_pitch += requested_pitch;

        let pitch = self.current_pitch - old_pitch;

        CameraMotion {
            right,
            up,
            forward,
            yaw,
            pitch,
        }
    }
}

impl Default for CameraController {
    fn default() -> Self {
        Self::new(5.0, 0.0025)
    }
}

struct App {
    last_render_time: Instant,
    scene: Scene,
    window: Option<Arc<Window>>,
    graphics: Option<Graphics>,
    controller: CameraController,
    camera: PerspectiveCamera<f32>,
}

impl App {
    fn new() -> Self {
        App {
            last_render_time: Instant::now(),
            window: None,
            graphics: None,
            scene: Scene::new(),
            controller: CameraController::default(),
            camera: PerspectiveCamera::new(800.0 / 600.0, 90.0f32.to_radians(), 0.1, 500.0),
        }
    }

    fn resize(&mut self, dim: PhysicalSize<u32>) {
        if let Some(graphics) = &mut self.graphics {
            graphics.resize((dim.width, dim.height));
        }
    }

    fn init(&mut self) -> anyhow::Result<()> {
        let Some(graphics) = &mut self.graphics else {
            anyhow::bail!("renderer is not initialized")
        };
        self.camera.transform.position = Vector::from([0.0, 0.0, -2.0]);

        let my_geometry = Shape3D::Cube {
            width: 1.0,
            height: 1.0,
            depth: 1.0,
        };

        let my_texture = Texture::open("./assets/happy-tree-C0rRZfsX.png")?;
        let ralsei_texture = Texture::open("./assets/ralsei-tanger-cover.jpg")?;

        let my_texture_material = graphics.create_texture_material(my_texture);
        let ralsei_texture_material = graphics.create_texture_material(ralsei_texture);

        let my_mesh = graphics.create_mesh(my_geometry, my_texture_material);
        let mut my_second_mesh = graphics.create_mesh(my_geometry, ralsei_texture_material);

        my_second_mesh.scale(Vector3::new(2.0, 2.0, 1.0));
        my_second_mesh.translate(Vector3::new(2.0, 2.0, 3.0));

        self.scene.add_actor(my_mesh);
        self.scene.add_actor(my_second_mesh);

        Ok(())
    }

    fn update(&mut self, dt: Duration) {
        let motion = self.controller.update(dt);

        let transform = &mut self.camera.transform;

        transform.rotate_local(Vector::from([1.0, 0.0, 0.0]), -motion.pitch);
        transform.rotate_world(Vector::from([0.0, 1.0, 0.0]), motion.yaw);

        transform.move_forward(motion.forward);
        transform.move_right(motion.right);
        transform.move_up(motion.up);
    }

    fn draw(&self) -> Result<(), RenderError> {
        let Some(graphics) = &self.graphics else {
            return Err(RenderError::SurfaceIsNotConfigured);
        };

        graphics.render(&self.scene, &self.camera)
    }

    fn handle_key(&self, _key_code: KeyCode) {
        // Handle your keyboard events here...
    }
}

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &winit::event_loop::ActiveEventLoop) {
        let window = Arc::new(
            event_loop
                .create_window(WindowAttributes::default())
                .unwrap(),
        );
        self.window = Some(window.clone());

        let context = pollster::block_on(GraphicsContext::new(window)).unwrap();
        self.graphics = Some(Graphics::new(context));
        self.init().unwrap();
    }

    fn window_event(
        &mut self,
        event_loop: &winit::event_loop::ActiveEventLoop,
        _window_id: winit::window::WindowId,
        event: winit::event::WindowEvent,
    ) {
        self.controller.process_event(&event);
        match event {
            WindowEvent::Resized(dim) => self.resize(dim),
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::RedrawRequested => {
                let now = Instant::now();
                let dt = now - self.last_render_time;
                self.last_render_time = now;
                self.update(dt);
                if let Err(err) = self.draw() {
                    panic!("{err}")
                }
                self.window.as_ref().unwrap().request_redraw();
            }
            WindowEvent::KeyboardInput { event, .. } => {
                if let PhysicalKey::Code(key_code) = event.physical_key
                    && event.state.is_pressed()
                {
                    self.handle_key(key_code);
                }
            }
            _ => {}
        }
    }
}

fn main() -> anyhow::Result<()> {
    env_logger::init();

    let event_loop = EventLoop::new()?;
    let mut app = App::new();

    event_loop.run_app(&mut app)?;
    Ok(())
}
