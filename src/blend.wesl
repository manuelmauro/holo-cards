// Colour, in sRGB, as CSS blends it.

fn luma(c: vec3<f32>) -> f32 {
    return dot(c, vec3<f32>(0.299, 0.587, 0.114));
}

// The CSS project's "sunpillar" palette, as a smooth repeating ramp.
fn sunpillar(t: f32) -> vec3<f32> {
    var c = array<vec3<f32>, 6>(
        vec3<f32>(1.000, 0.478, 0.460),
        vec3<f32>(1.000, 0.928, 0.380),
        vec3<f32>(0.659, 1.000, 0.380),
        vec3<f32>(0.520, 1.000, 0.968),
        vec3<f32>(0.480, 0.584, 1.000),
        vec3<f32>(0.847, 0.460, 1.000),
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

