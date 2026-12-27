// What a front end does to a card last: its edge, and the look of a card
// that is spent.

import package::{
    blend::luma,
    shape::fill,
    surface::{CardUniform, Surface},
};

const NIGHT: vec3<f32> = vec3<f32>(0.035, 0.028, 0.075);

// `col` with the card's edge drawn over it, all along its outline and into
// its frame.
fn trim(card: CardUniform, p: Surface, col: vec3<f32>) -> vec3<f32> {
    let dashed = step(0.001, card.dash);
    let reach = 0.5 * card.edge_width;
    let rim = fill(abs(p.outline + reach) - reach, p.aa);
    // Along the nearest side.
    let run = p.q.x + p.q.y * sign(p.q.x * p.half.y * p.half.y - p.q.y * p.half.x * p.half.x);
    let gap = dashed * step(0.5, fract(run / max(card.dash, 0.001)));
    let much = card.edge.a * max(rim, max(0.65, dashed) * p.frame);
    return mix(col, card.edge.rgb * (1.0 - gap), much);
}

// A spent card loses its colour, then its light.
fn spend(card: CardUniform, col: vec3<f32>) -> vec3<f32> {
    let spent = 1.0 - card.strength;
    let grey = mix(col, vec3<f32>(luma(col)), min(1.6 * spent, 1.0));
    return mix(grey, NIGHT, 0.72 * spent);
}
