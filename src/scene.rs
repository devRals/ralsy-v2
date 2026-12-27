use rals_math::transform::Transform;

pub struct Actor {
    pub transform: Transform<f32>,
}

#[derive(Default)]
pub struct Scene {
    pub(crate) actors: Vec<Actor>,
}

impl Scene {
    pub const fn new() -> Scene {
        Scene { actors: Vec::new() }
    }

    pub fn add_actor(&mut self, actor: impl Into<Actor>) {
        self.actors.push(actor.into())
    }
}
