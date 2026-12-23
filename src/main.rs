use rals_math::prelude::*;
use ralsy_v2::state::StandardState;
use std::{sync::Arc, time::Instant};
use winit::{
    application::ApplicationHandler, event::WindowEvent, event_loop::EventLoop,
    keyboard::PhysicalKey, window::WindowAttributes,
};

struct MyApp {
    state: Option<StandardState>,
    last_render_time: Instant,
    last_cursor_pos: (f32, f32),
}

impl MyApp {
    fn new() -> Self {
        MyApp {
            state: None,
            last_render_time: Instant::now(),
            last_cursor_pos: (0.0, 0.0),
        }
    }

    fn resize(&mut self, width: u32, height: u32) {
        if let Some(state) = &mut self.state {
            state.resize((width, height));
        }
    }
}

impl ApplicationHandler<StandardState> for MyApp {
    fn resumed(&mut self, event_loop: &winit::event_loop::ActiveEventLoop) {
        let window = Arc::new(
            event_loop
                .create_window(WindowAttributes::default())
                .unwrap(),
        );
        let state_fut = StandardState::new(window.clone());
        self.state = Some(pollster::block_on(state_fut).unwrap());
    }

    fn window_event(
        &mut self,
        event_loop: &winit::event_loop::ActiveEventLoop,
        _window_id: winit::window::WindowId,
        event: winit::event::WindowEvent,
    ) {
        let Some(state) = &mut self.state else {
            return;
        };

        match event {
            WindowEvent::Resized(dim) => self.resize(dim.width, dim.height),
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::RedrawRequested => {
                let now = Instant::now();
                let dt = now - self.last_render_time;
                self.last_render_time = now;
                state.update(dt);
                if let Err(render_err) = state.render() {
                    panic!("{render_err}")
                }
            }
            WindowEvent::KeyboardInput { event, .. } => {
                if let PhysicalKey::Code(key_code) = event.physical_key {
                    state.handle_key(event_loop, key_code, event.state.is_pressed())
                }
            }
            WindowEvent::CursorMoved {
                device_id: _,
                position,
            } => {
                let (dx, dy) = (
                    position.x as f32 - self.last_cursor_pos.0,
                    position.y as f32 - self.last_cursor_pos.1,
                );
                state.camera_controller.update_mouse(dx, dy);
            }
            _ => {}
        }
    }
}

impl ralsy_v2::application::App for MyApp {
    const DEFAULT_CLEAR_COLOR: rals_math::prelude::FVector4 = Vector4::new(0.0, 0.0, 0.0, 0.0);
}

fn main() -> anyhow::Result<()> {
    env_logger::init();

    let event_loop = EventLoop::with_user_event().build()?;
    let mut app = MyApp::new();

    event_loop.run_app(&mut app)?;
    Ok(())
}
