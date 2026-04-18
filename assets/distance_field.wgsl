#import bevy_core_pipeline::fullscreen_vertex_shader::FullscreenVertexOutput

@group(0) @binding(0) var screen_texture: texture_2d<f32>;
@group(0) @binding(1) var texture_sampler: sampler;
struct PostProcessSettings {
    size: u32,
}
@group(0) @binding(2) var<uniform> settings: PostProcessSettings;

fn grayscale(color: vec4<f32>) -> f32 {
    return 0.21 * color.x + 0.71 * color.y + 0.07 * color.z;
}

@fragment
fn fragment(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    // distance field search radius
    let size: f32 = f32(settings.size);
    let dims: vec2<u32> = textureDimensions(screen_texture);
    let pos: vec2<f32> = in.uv;

    var color: vec4<f32> = textureSample(screen_texture, texture_sampler, pos);

    return vec4(
        color.r,
        color.g,
        color.b,
        1.0
    );
}