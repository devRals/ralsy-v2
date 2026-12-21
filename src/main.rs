use std::time::Instant;

use ralsy_v2::{App, State};
use winit::{event_loop::EventLoop, window::Window};

fn main() -> anyhow::Result<()> {
    let event_loop = EventLoop::with_user_event().build()?;
    let mut app = App::new();

    let mut last_render_time = Instant::now();

    event_loop.run_app(&mut app)?;

    Ok(())
}
