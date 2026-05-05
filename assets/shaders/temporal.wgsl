#import bevy_core_pipeline::fullscreen_vertex_shader::FullscreenVertexOutput

@group(0) @binding(0) var screen_texture: texture_2d<f32>;
@group(0) @binding(1) var temporal_texture: texture_2d<f32>;
@group(0) @binding(2) var texture_sampler: sampler;

struct TemporalSettings {
    fade_speed: u32,
    heat_speed: u32,
    cool_speed: u32,
}

@group(0) @binding(3) var<uniform> settings: TemporalSettings;

@fragment
fn fragment(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    let color_a = textureSample(screen_texture, texture_sampler, in.uv);
    let color_b = textureSample(temporal_texture, texture_sampler, in.uv);

    if in.uv.x < 0.5 {
        return color_a;
    } else {
        return color_b;
    }
}