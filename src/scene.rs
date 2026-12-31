use std::{any::Any, marker::PhantomData};

use rals_math::transform::Transformation;

use crate::graphics::Draw;

pub trait Actor: Draw + Transformation<Scalar = f32> + Any {}

pub struct ActorHandle<A: Actor>(usize, PhantomData<A>);

#[derive(Default)]
pub struct Scene {
    pub(crate) actors: Vec<Box<dyn Actor>>,
}

impl Scene {
    pub const fn new() -> Scene {
        Scene { actors: Vec::new() }
    }

    pub fn add_actor<A: Actor + 'static>(&mut self, actor: A) -> ActorHandle<A> {
        let id = self.actors.len();
        self.actors.push(Box::new(actor));
        ActorHandle(id, PhantomData)
    }

    pub fn get_actor_mut<A: Actor>(&mut self, handle: ActorHandle<A>) -> Option<&mut Box<A>> {
        let actor = self.actors.get_mut(handle.0)?;

        <dyn Any>::downcast_mut(actor)
    }
}

impl Draw for Scene {
    fn draw<'a>(&self, pass: &mut wgpu::RenderPass<'_>, cx: &crate::graphics::RenderContext<'a>) {
        for actor in &self.actors {
            actor.draw(pass, cx);
        }
    }
}
