#import bevy_core_pipeline::fullscreen_vertex_shader::FullscreenVertexOutput

@group(0) @binding(0) var screen_texture: texture_2d<f32>;
@group(0) @binding(1) var temporal_texture: texture_2d<f32>;
@group(0) @binding(2) var texture_sampler: sampler;

struct TemporalSettings {
    fade_in_speed: u32,
    fade_out_speed: u32,
    heat_speed: u32,
    cool_speed: u32,
}

@group(0) @binding(3) var<uniform> settings: TemporalSettings;
const COLOR_STEP: f32 = 1.0 / 255.0;

// r = presence
// b = temperature
// g = nothing for now

@fragment
fn fragment(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    let render_color: vec4<f32> = textureSample(screen_texture, texture_sampler, in.uv);
    let temporal_color: vec4<f32> = textureSample(temporal_texture, texture_sampler, in.uv);

    var final_color: vec4<f32> = temporal_color;
    final_color.b = render_color.r;

    if render_color.r > 0.5 {
        // fill
        final_color.r += COLOR_STEP * f32(settings.fade_in_speed);
        final_color.g += COLOR_STEP * f32(settings.heat_speed);
    } else {
        // not fill
        final_color.r -= COLOR_STEP * f32(settings.fade_out_speed);
        final_color.g -= COLOR_STEP * f32(settings.cool_speed);
    }

    return final_color;
}