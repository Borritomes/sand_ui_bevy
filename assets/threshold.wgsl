#import bevy_core_pipeline::fullscreen_vertex_shader::FullscreenVertexOutput

@group(0) @binding(0) var screen_texture: texture_2d<f32>;
@group(0) @binding(1) var texture_sampler: sampler;
struct ThresholdShaderSettings {
    threshold: f32
}
@group(0) @binding(2) var<uniform> settings: ThresholdShaderSettings;

fn grayscale(color: vec4<f32>) -> f32 {
    return 0.21 * color.x + 0.71 * color.y + 0.07 * color.z;
}

fn is_filled(color: vec4<f32>) -> bool {
    return grayscale(color) >= 0.5;
}

@fragment
fn fragment(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    var color = select(
        1.0,
        0.0,
        grayscale(
            textureSample(screen_texture, texture_sampler, in.uv)
        ) < settings.threshold
    );
    return vec4(
        color,
        color,
        color,
        1.0
    );
}