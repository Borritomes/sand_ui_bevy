#import bevy_core_pipeline::fullscreen_vertex_shader::FullscreenVertexOutput

@group(0) @binding(0) var screen_texture: texture_2d<f32>;
@group(0) @binding(1) var texture_sampler: sampler;

struct SandSettings {
    fill_color: vec4<f32>,
    non_fill_color: vec4<f32>,
    noisiness: f32,
    distortion: f32,
}

@group(0) @binding(2) var<uniform> settings: SandSettings;

fn grayscale(color: vec4<f32>) -> f32 {
    return 0.21 * color.x + 0.71 * color.y + 0.07 * color.z;
}

fn lerp(start: f32, end: f32, alpha: f32) -> f32 {
    return start + (alpha * (end - start));
}

fn lerp_color(start: vec4<f32>, end: vec4<f32>, alpha: f32) -> vec4<f32> {
    return start + ((end - start) * alpha);
}

fn hash22(p: vec2<f32>) -> vec2<f32> {
  var p3 = fract(vec3<f32>(p.xyx) * vec3<f32>(0.1031, 0.1030, 0.0973));
  p3 += dot(p3, p3.yzx + 33.33);
  return fract((p3.xx + p3.yz) * p3.zy);
}

fn noise2d(p: vec2<f32>) -> f32 {
  let i = floor(p);
  let f = fract(p);
  let u = f * f * (3.0 - 2.0 * f);
  return mix(
    mix(dot(hash22(i + vec2<f32>(0.0, 0.0)), f - vec2<f32>(0.0, 0.0)),
        dot(hash22(i + vec2<f32>(1.0, 0.0)), f - vec2<f32>(1.0, 0.0)), u.x),
    mix(dot(hash22(i + vec2<f32>(0.0, 1.0)), f - vec2<f32>(0.0, 1.0)),
        dot(hash22(i + vec2<f32>(1.0, 1.0)), f - vec2<f32>(1.0, 1.0)), u.x), u.y);
}

@fragment
fn fragment(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    let sample: vec4<f32> = textureSample(screen_texture, texture_sampler, in.uv);
    
    let color: vec4<f32> = lerp_color(settings.non_fill_color, settings.fill_color, sample.r);

    // return vec4(noise2d(in.uv * 200.0));
    return sample;
}