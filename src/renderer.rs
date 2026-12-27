use std::time::Duration;

use rals_math::camera::Camera;
use winit::dpi::PhysicalSize;

use crate::{scene::Scene, state::State};

pub trait Draw {
    fn update(&mut self, dt: Duration);
    fn draw(&self, dt: Duration);
}

pub struct Renderer {
    state: State,
}

impl Renderer {
    pub const fn new(state: State) -> Renderer {
        Renderer { state }
    }

    pub fn resize(&mut self, dim: PhysicalSize<u32>) {
        self.state.resize(dim);
    }
}

impl Renderer {
    pub fn render(&self, scene: &Scene, camera: &impl Camera) {
        if !self.state.is_surface_configured {
            return;
        }

        todo!()
    }
}
