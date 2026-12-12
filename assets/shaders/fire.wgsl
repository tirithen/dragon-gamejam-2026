import bevy_sprite_render::mesh2d::functions::{get_world_from_local, mesh2d_position_local_to_clip};

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> params: vec4<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var sprite_texture: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(2) var sprite_sampler: sampler;

struct Vertex {
    @builtin(instance_index) instance_index: u32,
    @location(0) position: vec3<f32>,
    // Packed in Mesh::ATTRIBUTE_NORMAL: xy = velocity, z = alpha
    @location(1) velocity_alpha: vec3<f32>,
    @location(2) uv: vec2<f32>,
}

struct VertexOutput {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) uv: vec2<f32>,
    @location(1) alpha: f32,
}

@vertex
fn vertex(v: Vertex) -> VertexOutput {
    let interpolation_delta_time = params.x;
    let moved = vec3<f32>(v.position.xy + v.velocity_alpha.xy * interpolation_delta_time, v.position.z);
    let model = get_world_from_local(v.instance_index);

    var out: VertexOutput;
    out.clip_position = mesh2d_position_local_to_clip(model, vec4<f32>(moved, 1.0));
    out.uv = v.uv;
    out.alpha = v.velocity_alpha.z;
    return out;
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let tex = textureSample(sprite_texture, sprite_sampler, in.uv);
    return vec4<f32>(tex.rgb, tex.a * in.alpha);
}
