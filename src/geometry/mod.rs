use wgpu::util::DeviceExt;

use crate::vertices::Vertex;

pub mod shapes;

pub struct GeometryData {
    pub vertecies: Box<[Vertex]>,
    pub indices: Option<Box<[u32]>>,
}

impl GeometryData {
    pub fn new(vertecies: &[Vertex], indices: Option<&[u32]>) -> GeometryData {
        GeometryData {
            vertecies: Box::from(vertecies),
            indices: indices.map(Box::from),
        }
    }
}

pub struct GeometryBufferData {
    pub(crate) vertex_buffer: wgpu::Buffer,
    pub(crate) index_buffer: Option<wgpu::Buffer>,
    pub(crate) draw_count: usize,
}

pub trait Geometry {
    fn data(&self) -> GeometryData;

    fn buffer_data(&self, device: &wgpu::Device) -> GeometryBufferData {
        let data = self.data();

        let vertex_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: None,
            contents: bytemuck::cast_slice(&data.vertecies),
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::VERTEX,
        });

        let index_buffer = data.indices.as_ref().map(|indices| {
            device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: None,
                contents: bytemuck::cast_slice(indices),
                usage: wgpu::BufferUsages::INDEX,
            })
        });

        GeometryBufferData {
            vertex_buffer,
            index_buffer,
            draw_count: match data.indices {
                Some(indices) => indices.len(),
                None => data.vertecies.len(),
            },
        }
    }
}

impl<const N: usize> Geometry for [Vertex; N] {
    fn data(&self) -> GeometryData {
        GeometryData {
            vertecies: Box::new(*self),
            indices: None,
        }
    }
}
