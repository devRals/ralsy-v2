struct CameraUniform {
    view: mat4x4<f32>,
    proj: mat4x4<f32>,
};

struct Object {
    model: mat4x4<f32>};

@group(0) @binding(0)
var<uniform> camera: CameraUniform;
@group(1) @binding(0)
var<uniform> object: Object;

struct VertexInput {
    @location(0) position: vec3<f32>,
    @location(1) uv: vec2<f32>}

struct VertexOutput {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) uv: vec2<f32>}

@vertex
fn vs_main(
    in: VertexInput,
    @builtin(vertex_index) in_vertex_index: u32,
) -> VertexOutput {
    var out: VertexOutput;
    let mvp_matrix = camera.proj * camera.view * object.model;
    out.clip_position = mvp_matrix * vec4(in.position, 1.0);
    out.uv = in.uv;
    return out;
}

@group(2) @binding(0)
var t_diffuse: texture_2d<f32>;

@group(2) @binding(1)
var s_diffuse: sampler;

@fragment
fn fs_main(in: VertexOutput) -> @location(0) vec4<f32> {
    return textureSample(t_diffuse, s_diffuse, in.uv);
    //return vec4<f32>(1.0, 0.0, 1.0, 1.0);
}
