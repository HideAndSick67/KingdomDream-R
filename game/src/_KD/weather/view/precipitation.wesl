import bevy_sprite_render::mesh2d::vertex_output::VertexOutput;

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var atlas: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var atlas_sampler: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(2) var<uniform> frame: vec4<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(3) var<uniform> opacity: vec4<f32>;

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let uv = fract(vec2<f32>(in.world_position.x, -in.world_position.y));
    let rain = textureSample(atlas, atlas_sampler, frame.xy + uv * frame.zw);
    return vec4<f32>(rain.rgb, rain.a * opacity.x);
}
