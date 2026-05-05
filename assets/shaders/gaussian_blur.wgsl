// code from https://github.com/BorisBoutillier/bevy_camera_blur/blob/main/src/gaussian_blur/gaussian_blur.wgsl
#import bevy_core_pipeline::fullscreen_vertex_shader::FullscreenVertexOutput

@group(0) @binding(0) var screen_texture: texture_2d<f32>;
@group(0) @binding(1) var texture_sampler: sampler;

struct GaussianBlurSettings {
    kernel_size: i32,
    sampling_distance_factor: f32,
}

@group(0) @binding(2) var<uniform> settings: GaussianBlurSettings;

const SQ_TWO_PI:f32 = 2.5066282;
const E:f32 = 2.71828;

// Compute the the gaussian weight of the value 'v' given the 'sigma'.
fn gaussian_weight(v: i32, sigma: f32) -> f32 {
    let sigma_square = sigma * sigma;
    return (1.0 / (SQ_TWO_PI * sigma)) * pow(E, -f32(v * v) / (2.0 * sigma_square));
}

@fragment
fn horizontal_gaussian_blur(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    let sigma = f32(settings.kernel_size - 1) / 6.0;

    let upper = (settings.kernel_size - 1) / 2;
    let lower = -upper;
    var color = vec4(0.0);
    var weight_sum = 0.0;
    let texture_size = vec2<f32>(textureDimensions(screen_texture));
    let texel_size = 1.0 / texture_size;
    for (var x = lower; x <= upper ; x ++) {
        let uv = in.uv + vec2<f32>(f32(x) * settings.sampling_distance_factor * texel_size.x, 0.);
        let weight = gaussian_weight(x, sigma);
        color += weight * textureSample(screen_texture, texture_sampler, uv);
        weight_sum += weight;
    }
    return color / weight_sum;
}

@fragment
fn vertical_gaussian_blur(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    let sigma = f32(settings.kernel_size - 1) / 6.0;

    let upper = (settings.kernel_size - 1) / 2;
    let lower = -upper;
    var color = vec4(0.0);
    var weight_sum = 0.0;
    let texture_size = vec2<f32>(textureDimensions(screen_texture));
    let texel_size = 1.0 / texture_size;
    for (var y = lower; y <= upper ; y ++) {
        let uv = in.uv + vec2<f32>(0.0, f32(y) * settings.sampling_distance_factor * texel_size.y);
        let weight = gaussian_weight(y, sigma);
        color += weight * textureSample(screen_texture, texture_sampler, uv);
        weight_sum += weight;
    }
    return color / weight_sum;
}