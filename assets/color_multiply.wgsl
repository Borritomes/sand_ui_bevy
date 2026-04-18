#import bevy_core_pipeline::fullscreen_vertex_shader::FullscreenVertexOutput

@group(0) @binding(0) var screen_texture: texture_2d<f32>;
@group(0) @binding(1) var texture_sampler: sampler;
struct DistanceFieldSettings {
    color: vec4<f32>
}
@group(0) @binding(2) var<uniform> settings: DistanceFieldSettings;

fn grayscale(color: vec4<f32>) -> f32 {
    return 0.21 * color.x + 0.71 * color.y + 0.07 * color.z;
}

fn is_filled(color: vec4<f32>) -> bool {
    return grayscale(color) >= 0.5;
}

fn rand(n: vec2<f32>) -> f32 {
    return fract(sin(dot(n, vec2<f32>(12.9898, 4.1414))) * 43758.5453);
}

@fragment
fn fragment(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    var color = settings.color;
    color.r = rand(in.uv);
    color.g = rand(vec2(color.r, color.b));
    color.b = rand(vec2(color.r, color.g));

    return textureSample(
        screen_texture,
        texture_sampler,
        in.uv
    ) * color;
}