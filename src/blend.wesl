// Colour, in sRGB, as CSS blends it.

fn luma(c: vec3<f32>) -> f32 {
    return dot(c, vec3<f32>(0.299, 0.587, 0.114));
}

// A rainbow, as a smooth repeating ramp: hues 60 degrees apart in OKLCH, from
// 10, all at a lightness of 0.82, so that no band is brighter than another.
fn sunpillar(t: f32) -> vec3<f32> {
    var c = array<vec3<f32>, 6>(
        vec3<f32>(0.997, 0.661, 0.710),
        vec3<f32>(0.982, 0.706, 0.364),
        vec3<f32>(0.627, 0.850, 0.363),
        vec3<f32>(0.365, 0.860, 0.832),
        vec3<f32>(0.590, 0.789, 0.996),
        vec3<f32>(0.863, 0.683, 0.998),
    );
    let x = fract(t) * 6.0;
    let i = u32(floor(x)) % 6u;
    let j = (i + 1u) % 6u;
    return mix(c[i], c[j], smoothstep(0.0, 1.0, fract(x)));
}

// CSS blend modes.
fn color_dodge(b: vec3<f32>, s: vec3<f32>) -> vec3<f32> {
    return min(b / max(vec3<f32>(1.0) - s, vec3<f32>(0.001)), vec3<f32>(1.0));
}

fn overlay(b: vec3<f32>, s: vec3<f32>) -> vec3<f32> {
    let lo = 2.0 * b * s;
    let hi = vec3<f32>(1.0) - 2.0 * (vec3<f32>(1.0) - b) * (vec3<f32>(1.0) - s);
    return mix(lo, hi, step(vec3<f32>(0.5), b));
}

fn screen(b: vec3<f32>, s: vec3<f32>) -> vec3<f32> {
    return vec3<f32>(1.0) - (vec3<f32>(1.0) - b) * (vec3<f32>(1.0) - s);
}

