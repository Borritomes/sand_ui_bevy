#import bevy_core_pipeline::fullscreen_vertex_shader::FullscreenVertexOutput

//ai slop
//rewrite later
@group(0) @binding(0) var screen_texture: texture_2d<f32>;
@group(0) @binding(1) var texture_sampler: sampler;
struct SmoothSdfSettings {
    threshold: f32,
}
@group(0) @binding(2) var<uniform> settings: SmoothSdfSettings;

@fragment
fn fragment(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    let in_color = textureSample(screen_texture, texture_sampler, in.uv);
    let dims = vec2<f32>(textureDimensions(screen_texture));
    let texel_size = 1.0 / dims;
    let radius = 16.0;
    
    var total_influence = 0.0; 
    let radius_int = i32(radius);

    // BRUTE FORCE NEIGHBORHOOD SUM
    for (var y = -radius_int; y <= radius_int; y++) {
        for (var x = -radius_int; x <= radius_int; x++) {
            let offset = vec2<f32>(f32(x), f32(y)) * texel_size;
            let pixel_val = textureSample(screen_texture, texture_sampler, in.uv + offset).r;
            
            // Only "solid" pixels exert pull
            if (pixel_val > 0.5) {
                let d = length(vec2<f32>(f32(x), f32(y)));
                
                // FALLOFF: This curve creates the "surface tension"
                // It must go from 1.0 (at d=0) to 0.0 (at d=radius)
                let weight = clamp(1.0 - (d / radius), 0.0, 1.0);
                
                // Squaring the weight makes the 'melt' look more organic
                total_influence += weight * weight * weight; 
            }
        }
    }

    // THRESHOLDING
    // Instead of an 'if' statement, use smoothstep for a soft-edged blob
    let edge = smoothstep(settings.threshold - 0.1, settings.threshold + 0.1, total_influence);

    return vec4<f32>(edge, edge, edge, 1.0);
}