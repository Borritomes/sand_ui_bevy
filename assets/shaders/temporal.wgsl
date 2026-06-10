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
const MAX_R: f32 = 1.0;
const MAX_G: f32 = 1.0;

// r = presence
// b = temperature
// g = nothing for now

@fragment
fn fragment(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    let render_color: vec4<f32> = textureSample(screen_texture, texture_sampler, in.uv);
    var temporal_color: vec4<f32> = textureSample(temporal_texture, texture_sampler, in.uv);
    // if temporal_color.r > 1.0 {
    //     temporal_color.r = 1.0;
    // }
    // if temporal_color.g > 1.0 {
    //     temporal_color.g = 1.0;
    // }
    // if temporal_color.b > 1.0 {
    //     temporal_color.b = 1.0;
    // }
    
    var final_color: vec4<f32> = temporal_color;
    final_color.b = 0.0;
    // if temporal_color.r > 1.0 {
    //     final_color.b = 1.0;
    // }
    // final_color.b = temporal_color.g;

    // fade_in_speed: 50,
    // fade_out_speed: 15,
    // heat_speed: 6,
    // cool_speed: 2,
    if render_color.r > 0.5 {
        // fill
        // final_color.r += 0.5;
        // final_color.g += 0.06;
        final_color.r += COLOR_STEP * f32(settings.fade_in_speed);
        final_color.g += COLOR_STEP * f32(settings.heat_speed);
    } else {
        // not fill
        // final_color.r -= 0.15;
        // final_color.g -= 0.02;
        final_color.r -= COLOR_STEP * f32(settings.fade_out_speed);
        final_color.g -= COLOR_STEP * f32(settings.cool_speed);
    }

    if final_color.r > MAX_R {
        final_color.r = MAX_R;
    }
    if final_color.r < 0.0 {
        final_color.r = 0.0;
    }

    if final_color.g > MAX_G {
        final_color.g = MAX_G;
    }
    if final_color.g < 0.0 {
        final_color.g = 0.0;
    }

    return final_color;
}