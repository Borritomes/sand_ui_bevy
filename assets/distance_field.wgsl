#import bevy_core_pipeline::fullscreen_vertex_shader::FullscreenVertexOutput
/*#import bevy_core_pipeline::fullscreen_vertex_shader::FullscreenVertexOutput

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
}*/

@group(0) @binding(0) var source_texture: texture_2d<f32>;
@group(0) @binding(1) var source_sampler: sampler;

struct DistanceFieldSettings {
    size: f32, // How far to look for an edge
}
@group(0) @binding(2) var<uniform> settings: DistanceFieldSettings;

fn smin(a: f32, b: f32, k: f32) -> f32 {
    let h = clamp(0.5 + 0.5 * (b - a) / k, 0.0, 1.0);
    return mix(b, a, h) - k * h * (1.0 - h);
}

@fragmenta
fn fragment(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    let uv = in.uv;
    let dims = textureDimensions(source_texture);
    let texel_size = 1.0 / vec2<f32>(dims);
    let color = textureSample(source_texture, source_sampler, uv);
    
    // Sample the center pixel to see if we are inside or outside
    let is_inside = textureSample(source_texture, source_sampler, uv).r > 0.5;
    
    var min_dist = f32(settings.size);
    let radius_int = i32(settings.size);
    var g = 0.0;

    // Brute force: check every pixel in a box around the current one
    for (var y: i32 = -radius_int; y < radius_int; y++) {
        for (var x: i32 = -radius_int; x < radius_int; x++) {
            let offset = vec2<f32>(f32(x), f32(y)) * texel_size;
            let neighbor_inside: bool = textureSample(source_texture, source_sampler, uv + offset).r > 0.5;

            // If we find a pixel that is different from ours, it's an "edge"

            if neighbor_inside == false && is_inside == true {
                g = 1.0;
            }
            if (neighbor_inside != is_inside) {
                let dist = length(vec2<f32>(f32(x), f32(y)));
                min_dist = smin(min_dist, dist, 0.5);
            }
        }
    }

    // Map to 0.0 - 1.0 range (Valve style)
    // 0.5 is the edge, 1.0 is deep inside, 0.0 is far outside
    var sdf_val = 1.0;
    if (is_inside) {
        sdf_val = 0.5 + ((min_dist / settings.size) * 0.5);
    } else {
        sdf_val = 0.5 - ((min_dist / settings.size) * 0.5);
    }

    return vec4<f32>(sdf_val, sdf_val, sdf_val, 1.0);
}