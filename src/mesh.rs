use rals_math::transform::{Transform, Transformation};
use wgpu::util::{BufferInitDescriptor, DeviceExt};

use crate::{
    context::GraphicsContext,
    geometry::{Geometry, GeometryBufferData},
    graphics::Draw,
    material::{Material, MaterialData},
    resource_manager::ResourceManager,
    scene::Actor,
};

pub struct Mesh {
    geometry: GeometryBufferData,
    material: MaterialData,

    transform: Transform<f32>,
    model_matrix_bg: wgpu::BindGroup,
    model_matrix_buffer: wgpu::Buffer,
}

impl Mesh {
    pub fn new<G: Geometry, M: Material>(
        context: &GraphicsContext,
        resource_manager: &ResourceManager,
        geometry: G,
        material: M,
    ) -> Mesh {
        let transform = Transform::default();
        let model_matrix_buffer = context.device().create_buffer_init(&BufferInitDescriptor {
            label: None,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            contents: bytemuck::cast_slice(&[transform.model_matrix().transpose()]),
        });

        let model_mat_bg_layout = &resource_manager
            .defaults
            .camera_resources
            .model_matrix_bg_layout;
        let model_matrix_bg = context
            .device()
            .create_bind_group(&wgpu::BindGroupDescriptor {
                label: None,
                layout: model_mat_bg_layout,
                entries: &[wgpu::BindGroupEntry {
                    binding: 0,
                    resource: model_matrix_buffer.as_entire_binding(),
                }],
            });

        Mesh {
            geometry: geometry.buffer_data(context.device()),
            material: material.data(),
            transform,

            model_matrix_bg,
            model_matrix_buffer,
        }
    }
}

impl Transformation for Mesh {
    type Scalar = f32;

    fn transform(&self) -> Transform<Self::Scalar> {
        self.transform
    }

    fn transform_mut(&mut self) -> &mut Transform<Self::Scalar> {
        &mut self.transform
    }
}

impl Draw for Mesh {
    fn draw<'a>(&self, pass: &mut wgpu::RenderPass<'_>, cx: &crate::graphics::RenderContext<'a>) {
        let pipeline = &cx.resource_manager.defaults.camera_resources.pipeline;
        let model_mat = self.transform.model_matrix().transpose();
        let object_model_mat_buffer = &self.model_matrix_buffer;
        let camera_bind_group = &cx.resource_manager.defaults.camera_resources.proj_view_bg;
        let model_matrix_bg = &self.model_matrix_bg;

        self.material.apply(pass, cx);

        cx.queue.write_buffer(
            object_model_mat_buffer,
            0,
            bytemuck::cast_slice(&[model_mat]),
        );

        pass.set_pipeline(pipeline);
        pass.set_bind_group(0, camera_bind_group, &[]);
        pass.set_bind_group(1, model_matrix_bg, &[]);

        let vertex_buffer = &self.geometry.vertex_buffer;
        pass.set_vertex_buffer(0, vertex_buffer.slice(..));

        let draw_count = self.geometry.draw_count;
        match &self.geometry.index_buffer {
            Some(index_buffer) => {
                pass.set_index_buffer(index_buffer.slice(..), wgpu::IndexFormat::Uint32);
                pass.draw_indexed(0..draw_count as u32, 0, 0..1);
            }
            None => pass.draw(0..draw_count as u32, 0..1),
        }
    }
}

impl Actor for Mesh {}
