use rals_math::vectors::Vector;

use crate::vertices::Vertex;

pub(super) fn vertecies(w: f32, h: f32, d: f32) -> [Vertex; 22] {
    let hw = w * 0.5;
    let hh = h * 0.5;
    let hd = d * 0.5;

    [
        Vertex {
            pos: Vector::from([-hw, -hh, hd]),
            uv: Vector::from([0.0, 0.0]),
        },
        Vertex {
            pos: Vector::from([hw, -hh, hd]),
            uv: Vector::from([1.0, 0.0]),
        },
        Vertex {
            pos: Vector::from([hw, hh, hd]),
            uv: Vector::from([1.0, 1.0]),
        },
        Vertex {
            pos: Vector::from([-hw, hh, hd]),
            uv: Vector::from([0.0, 1.0]),
        },
        Vertex {
            pos: Vector::from([hw, -hh, -hd]),
            uv: Vector::from([0.0, 0.0]),
        },
        Vertex {
            pos: Vector::from([-hw, -hh, -hd]),
            uv: Vector::from([1.0, 0.0]),
        },
        Vertex {
            pos: Vector::from([-hw, hh, -hd]),
            uv: Vector::from([1.0, 1.0]),
        },
        Vertex {
            pos: Vector::from([hw, hh, -hd]),
            uv: Vector::from([0.0, 1.0]),
        },
        Vertex {
            pos: Vector::from([-hw, -hh, -hd]),
            uv: Vector::from([0.0, 0.0]),
        },
        Vertex {
            pos: Vector::from([-hw, hh, -hd]),
            uv: Vector::from([0.0, 1.0]),
        },
        Vertex {
            pos: Vector::from([hw, -hh, hd]),
            uv: Vector::from([0.0, 0.0]),
        },
        Vertex {
            pos: Vector::from([hw, -hh, -hd]),
            uv: Vector::from([1.0, 0.0]),
        },
        Vertex {
            pos: Vector::from([hw, hh, -hd]),
            uv: Vector::from([1.0, 1.0]),
        },
        Vertex {
            pos: Vector::from([hw, hh, hd]),
            uv: Vector::from([0.0, 1.0]),
        },
        Vertex {
            pos: Vector::from([-hw, hh, hd]),
            uv: Vector::from([0.0, 0.0]),
        },
        Vertex {
            pos: Vector::from([hw, hh, hd]),
            uv: Vector::from([1.0, 0.0]),
        },
        Vertex {
            pos: Vector::from([hw, hh, -hd]),
            uv: Vector::from([1.0, 1.0]),
        },
        Vertex {
            pos: Vector::from([-hw, hh, -hd]),
            uv: Vector::from([0.0, 1.0]),
        },
        Vertex {
            pos: Vector::from([-hw, -hh, -hd]),
            uv: Vector::from([0.0, 0.0]),
        },
        Vertex {
            pos: Vector::from([hw, -hh, -hd]),
            uv: Vector::from([1.0, 0.0]),
        },
        Vertex {
            pos: Vector::from([hw, -hh, hd]),
            uv: Vector::from([1.0, 1.0]),
        },
        Vertex {
            pos: Vector::from([-hw, -hh, hd]),
            uv: Vector::from([0.0, 1.0]),
        },
    ]
}

pub(super) const fn indices() -> &'static [u32] {
    &[
        0, 1, 2, /*    */ 2, 3, 0, // front
        4, 5, 6, /*    */ 6, 7, 4, // back
        8, 9, 10, /*   */ 10, 11, 8, // left
        12, 13, 14, /* */ 14, 15, 12, // right
        16, 17, 18, /* */ 18, 19, 16, // top
        20, 21, 22, /*  */ 22, 23, 20, // bottom
    ]
}
