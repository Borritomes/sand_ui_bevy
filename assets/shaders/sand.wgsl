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

fn lerp_2(start: vec2<f32>, end: vec2<f32>, alpha: f32) -> vec2<f32> {
    return start + ((end - start) * alpha);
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

fn permute_four(x: vec4<f32>) -> vec4<f32> { return ((x * 34. + 1.) * x) % vec4<f32>(289.); }
fn fade_two(t: vec2<f32>) -> vec2<f32> { return t * t * t * (t * (t * 6. - 15.) + 10.); }

fn perlin_noise_2d(P: vec2<f32>) -> f32 {
    var Pi: vec4<f32> = floor(P.xyxy) + vec4<f32>(0., 0., 1., 1.);
    let Pf = fract(P.xyxy) - vec4<f32>(0., 0., 1., 1.);
    Pi = Pi % vec4<f32>(289.); // To avoid truncation effects in permutation
    let ix = Pi.xzxz;
    let iy = Pi.yyww;
    let fx = Pf.xzxz;
    let fy = Pf.yyww;
    let i = permute_four(permute_four(ix) + iy);
    var gx: vec4<f32> = 2. * fract(i * 0.0243902439) - 1.; // 1/41 = 0.024...
    let gy = abs(gx) - 0.5;
    let tx = floor(gx + 0.5);
    gx = gx - tx;
    var g00: vec2<f32> = vec2<f32>(gx.x, gy.x);
    var g10: vec2<f32> = vec2<f32>(gx.y, gy.y);
    var g01: vec2<f32> = vec2<f32>(gx.z, gy.z);
    var g11: vec2<f32> = vec2<f32>(gx.w, gy.w);
    let norm = 1.79284291400159 - 0.85373472095314 *
        vec4<f32>(dot(g00, g00), dot(g01, g01), dot(g10, g10), dot(g11, g11));
    g00 = g00 * norm.x;
    g01 = g01 * norm.y;
    g10 = g10 * norm.z;
    g11 = g11 * norm.w;
    let n00 = dot(g00, vec2<f32>(fx.x, fy.x));
    let n10 = dot(g10, vec2<f32>(fx.y, fy.y));
    let n01 = dot(g01, vec2<f32>(fx.z, fy.z));
    let n11 = dot(g11, vec2<f32>(fx.w, fy.w));
    let fade_xy = fade_two(Pf.xy);
    let n_x = mix(vec2<f32>(n00, n01), vec2<f32>(n10, n11), vec2<f32>(fade_xy.x));
    let n_xy = mix(n_x.x, n_x.y, fade_xy.y);
    return 2.3 * n_xy;
}

const m_two: mat2x2<f32> = mat2x2<f32>(vec2<f32>(0.8, 0.6), vec2<f32>(-0.6, 0.8));
fn fbm(p_in: vec2<f32>) -> f32 {
    var p = p_in;

    var f: f32 = 0.;
    f = f + 0.5000 * perlin_noise_2d(p); p = m_two * p * 2.02;
    f = f + 0.2500 * perlin_noise_2d(p); p = m_two * p * 2.03;
    f = f + 0.1250 * perlin_noise_2d(p); p = m_two * p * 2.01;
    perlin_noise_2d(p);
    return f / 0.9375;
}

@fragment
fn fragment(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    let dims: vec2<f32> = vec2<f32>(textureDimensions(screen_texture));
    let fill_noisiness: f32 = 0.25;
    let non_fill_noisiness: f32 = 0.05;

    let distortion: f32 = 0.013 / (dims.x / 1024);

    let mask_contrast:f32 = 2.0;
    var fill_contrast: f32 = 2.5;
    let fill_glow_threshold = 0.5;
    
    let scale: f32 = dims.x;
    let sand_scale: f32 = dims.x;
    let mask_scale: f32 = dims.x / 2;
    let lighten_scale: f32 = 6.0;
    
    let y_seed: vec2<f32> = vec2(0.8321, 0.4311);

    // let dims: vec2<f32> = vec2<f32>(textureDimensions(screen_texture));
    
    let resolution_y: f32 = dims.y;
    let resolution_x: f32 = resolution_y * (dims.x / dims.y);
    let resolution: vec2<f32> = vec2(resolution_x, resolution_y);
    var uv: vec2<f32> = (floor(in.uv * resolution) / resolution);

    let original_color = textureSample(screen_texture, texture_sampler, in.uv);
    uv = vec2(
        lerp(uv.x, fbm(uv * scale) + 0.2, distortion),
        lerp(uv.y, fbm((uv * scale) + y_seed) + 0.4, distortion)
    );
    let sample: vec4<f32> = textureSample(screen_texture, texture_sampler, uv);

    // red: 0.008023192,
    // green: 0.76052463,
    // blue: 0.5583405,
    // alpha: 1.0,
    var fill: vec4<f32> = settings.fill_color;
    var non_fill: vec4<f32> = settings.non_fill_color;
    
    let sand_noise = fbm(((uv + 0.0781) * sand_scale)) * 2;
    let sand_noise_color = vec4(sand_noise, sand_noise, sand_noise, 1.0);

    let mask_noise = fbm(((uv + 0.0441) * mask_scale)) * mask_contrast;
    var lighten_noise = fbm(in.uv * lighten_scale);
    if lighten_noise > 0.125 {
        // return vec4(vec3(lighten_noise), 1.0);
        lighten_noise *= lerp(1, 2, lighten_noise);
    } else {
        lighten_noise /= 1.125;
    }
    lighten_noise /= 2;
    // return vec4(vec3(mask_noise), 1.0);
    if (sand_noise > fill_glow_threshold) && (sample.r == 1.0) {
        // return vec4(1.0, 0.0, 0.0, 1.0);
        fill_contrast *= 99999;
    }

    fill = lerp_color(
        fill ,
        (sand_noise_color * fill_contrast),
        fill_noisiness
    );
    non_fill = lerp_color(
        non_fill,
        (sand_noise_color + lighten_noise),
        non_fill_noisiness
    );

    // let fullness = sample.r - (1.0 - sample.g) * 1.5;

    // if (mask_noise + 0.2 > fullness) && ((fullness != 1.0) && (sample.g != 1.1)) {
    //     // return vec4(1.0, 0.0, 0.0, 1.0);
    //     fill = non_fill;
    // }

    if (mask_noise > sample.g - 0.3) && (sample.g != 1.0) {
        fill = non_fill;
    }

    // return vec4(vec3(mask_noise + sample.r), 1.0);

    var color: vec4<f32> = lerp_color(non_fill, fill, sample.r);
    // color.b = original_color.g;

    return color;
}