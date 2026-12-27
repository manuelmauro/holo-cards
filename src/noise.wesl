// Hashes and noise, for anything that has to look random and stay put.

fn hash21(p: vec2<f32>) -> f32 {
    var p3 = fract(vec3<f32>(p.x, p.y, p.x) * 0.1031);
    p3 += dot(p3, p3.yzx + 33.33);
    return fract((p3.x + p3.y) * p3.z);
}

fn hash22(p: vec2<f32>) -> vec2<f32> {
    var p3 = fract(vec3<f32>(p.x, p.y, p.x) * vec3<f32>(0.1031, 0.1030, 0.0973));
    p3 += dot(p3, p3.yzx + 33.33);
    return fract((p3.xx + p3.yz) * p3.zy);
}

fn value_noise(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    let a = hash21(i);
    let b = hash21(i + vec2<f32>(1.0, 0.0));
    let c = hash21(i + vec2<f32>(0.0, 1.0));
    let d = hash21(i + vec2<f32>(1.0, 1.0));
    return mix(mix(a, b, u.x), mix(c, d, u.x), u.y);
}

fn fbm(p_in: vec2<f32>) -> f32 {
    var p = p_in;
    var sum = 0.0;
    var amp = 0.5;
    for (var i = 0; i < 4; i++) {
        sum += amp * value_noise(p);
        p = p * 2.03 + vec2<f32>(1.7, 9.2);
        amp *= 0.5;
    }
    return sum;
}

// Stars in a field of cells, `size` across, in one cell of three. They
// twinkle as `time` goes on; at 0 they are still.
fn stars(p: vec2<f32>, size: f32, time: f32) -> f32 {
    let cell = floor(p);
    let h = hash22(cell);
    let f = fract(p) - 0.5 - (h - 0.5) * 0.6;
    let twinkle = 1.0 + 0.4 * sin(time * (1.0 + h.y * 3.0) + h.x * 40.0) * step(0.0001, time);
    return smoothstep(size, 0.0, length(f)) * step(h.x, 0.35) * (0.5 + 0.5 * h.y) * twinkle;
}
