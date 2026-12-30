// Shapes, as signed distances with y down, and their anti-aliased fill.

fn turn(p: vec2<f32>, angle: f32) -> vec2<f32> {
    let c = cos(angle);
    let s = sin(angle);
    return vec2<f32>(c * p.x + s * p.y, -s * p.x + c * p.y);
}

// Anti-aliased fill of a signed distance.
fn fill(d: f32, aa: f32) -> f32 {
    return clamp(0.5 - d / aa, 0.0, 1.0);
}

fn sd_box(p: vec2<f32>, half: vec2<f32>) -> f32 {
    let q = abs(p) - half;
    return length(max(q, vec2<f32>(0.0))) + min(max(q.x, q.y), 0.0);
}
fn sd_round_box(p: vec2<f32>, half: vec2<f32>, r: f32) -> f32 {
    return sd_box(p, half - r) - r;
}
