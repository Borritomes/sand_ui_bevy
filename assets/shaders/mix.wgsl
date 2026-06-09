#import bevy_core_pipeline::fullscreen_vertex_shader::FullscreenVertexOutput

@group(0) @binding(0) var texture_a: texture_2d<f32>;
@group(0) @binding(1) var texture_b: texture_2d<f32>;
@group(0) @binding(2) var texture_sampler: sampler;

struct MixSettings {
    alpha: f32,
}

@group(0) @binding(3) var<uniform> settings: MixSettings;

fn grayscale(color: vec4<f32>) -> f32 {
    return 0.21 * color.x + 0.71 * color.y + 0.07 * color.z;
}

@fragment
fn fragment(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    let color_a: vec4<f32> = textureSample(texture_a, texture_sampler, in.uv);
    let color_b: vec4<f32> = textureSample(texture_b, texture_sampler, in.uv);

    return mix(color_a, color_b, settings.alpha);
}