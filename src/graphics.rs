use rals_math::camera::Camera;

use crate::{
    context::{GraphicsContext, RenderError},
    geometry::Geometry,
    material::Material,
    mesh::Mesh,
    resource_manager::ResourceManager,
    texture::{Texture, TextureMaterial},
};

#[derive(Clone, Copy)]
pub struct RenderContext<'a> {
    pub resource_manager: &'a ResourceManager,
    pub queue: &'a wgpu::Queue,
}

pub trait Draw {
    fn draw<'a>(&self, pass: &mut wgpu::RenderPass<'_>, cx: &RenderContext<'a>);
}

pub struct Graphics {
    context: GraphicsContext,
    resource_manager: ResourceManager,
}

impl Graphics {
    pub fn new(context: GraphicsContext) -> Graphics {
        Graphics {
            resource_manager: ResourceManager::new(&context),
            context,
        }
    }

    pub const fn context(&self) -> &GraphicsContext {
        &self.context
    }

    pub const fn resource_manager(&self) -> &ResourceManager {
        &self.resource_manager
    }

    pub fn resize(&mut self, dim: (u32, u32)) {
        self.context.resize(dim);
    }

    pub fn create_mesh<G: Geometry, M: Material>(&self, geometry: G, material: M) -> Mesh {
        Mesh::new(&self.context, &self.resource_manager, geometry, material)
    }

    pub fn create_texture_material(&self, texture: Texture) -> TextureMaterial {
        texture.into_material(&self.context, &self.resource_manager)
    }

    pub fn render<C: Camera<Scalar = f32>>(
        &self,
        drawable: &impl Draw,
        camera: &C,
    ) -> Result<(), RenderError> {
        let (view_mat, proj_mat) = (
            camera.view_matrix().transpose(),
            camera.projection_matrix().transpose(),
        );
        let queue = self.context.queue();
        let cam_resources = &self.resource_manager.defaults.camera_resources;
        queue.write_buffer(
            &cam_resources.proj_view_buffer,
            0,
            bytemuck::cast_slice(&[view_mat, proj_mat]),
        );

        let mut frame = match self.context.aquire_frame()? {
            Some(f) => f,
            None => return Ok(()),
        };

        let default_pipeline = &self.resource_manager.defaults.camera_resources.pipeline;

        {
            let mut pass = frame.begin_render_pass(wgpu::Color::TRANSPARENT);
            pass.set_pipeline(default_pipeline);
            pass.set_bind_group(0, &cam_resources.proj_view_bg, &[]);
            let resource_manager = &self.resource_manager;

            let render_context = RenderContext {
                resource_manager,
                queue,
            };

            drawable.draw(&mut pass, &render_context);
        }
        self.context.submit_frame(frame)
    }
}
