use bytemuck::{Pod, Zeroable};
use rals_math::vectors::{FVector2, FVector3};

#[repr(C)]
#[derive(Clone, Copy, PartialEq, PartialOrd, Pod, Zeroable)]
pub struct Vertex {
    pub position: FVector3,
    pub tex_coords: FVector2,
}

impl Vertex {
    pub const fn desc() -> wgpu::VertexBufferLayout<'static> {
        wgpu::VertexBufferLayout {
            array_stride: core::mem::size_of::<Vertex>() as u64,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &[
                wgpu::VertexAttribute {
                    format: wgpu::VertexFormat::Float32x3,
                    offset: core::mem::offset_of!(Vertex, position) as u64,
                    shader_location: 0,
                },
                wgpu::VertexAttribute {
                    format: wgpu::VertexFormat::Float32x2,
                    offset: core::mem::offset_of!(Vertex, tex_coords) as u64,
                    shader_location: 1,
                },
            ],
        }
    }
}
