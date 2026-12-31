use super::{Geometry, GeometryData};

mod cube;

#[derive(Clone, Copy)]
pub enum Shape3D {
    Cube { width: f32, height: f32, depth: f32 },
}

impl Geometry for Shape3D {
    fn data(&self) -> GeometryData {
        match self {
            Shape3D::Cube {
                width,
                height,
                depth,
            } => GeometryData::new(
                &cube::vertecies(*width, *height, *depth),
                Some(cube::indices()),
            ),
        }
    }
}
