// The foils, after those of pokemon-cards-css: light over a printed card
// that moves with the card's pose, and a gilding and a glare to go with
// any of them. A shader with a foil of its own calls it instead of, or
// after, `apply`.

import package::{
    blend::{color_dodge, luma, overlay, screen, sunpillar},
    noise::{fbm, hash21, hash22, stars, value_noise},
    surface::{CardUniform, Surface},
};

// Must match `Pattern` and `Reach` in `foil.rs`.
const PILLARS: u32 = 1u;
const BRUSHED: u32 = 2u;
const COSMOS: u32 = 3u;
const RAINBOW: u32 = 4u;
const DIAMONDS: u32 = 5u;
const GOLD: u32 = 6u;

const OVER_ART: u32 = 0u;
const OVER_FRAME: u32 = 1u;
const AROUND_ART: u32 = 2u;

// How much foil the card's `reach` lets lie here, kept clear of its ink.
fn window_at(card: CardUniform, p: Surface) -> f32 {
    let clear = 1.0 - 0.85 * p.ink;
    let inside = p.art * (1.0 - p.frame);
    switch card.reach {
        case OVER_ART: { return inside * clear; }
        case OVER_FRAME: { return max(inside * clear, p.frame); }
        case AROUND_ART: { return (1.0 - p.art) * clear; }
        default: { return clear; }
    }
}

// Flakes with a random facet each, that light up when the view lines up with
// it, so that different ones catch the light as the card moves.
fn glitter(s: vec2<f32>, look: vec2<f32>, density: f32, coverage: f32, seed: f32) -> vec3<f32> {
    let g = s * density;
    let cell = floor(g);
    if (hash21(cell * 1.31 + 4.2) > coverage) {
        return vec3<f32>(0.0);
    }
    let h = hash22(cell + seed * 7.0);
    let facet = (h - 0.5) * 1.3;
    let catchlight = smoothstep(0.20, 0.0, distance(look * 1.6, facet));
    let f = fract(g) - 0.5 - (hash22(cell + 9.1) - 0.5) * 0.5;
    let star = max(0.0, 1.0 - length(f) * 4.0)
        + max(0.0, 1.0 - abs(f.x) * 14.0 - abs(f.y) * 2.5) * 0.6
        + max(0.0, 1.0 - abs(f.y) * 14.0 - abs(f.x) * 2.5) * 0.6;
    return sunpillar(h.x * 2.0 + look.x) * star * catchlight;
}

// The card's foil, its gilding and its glare, over what is printed.
fn apply(card: CardUniform, printed: Surface) -> Surface {
    var p = lay(card, printed);
    p = gild(p, card.gilding * max(window_at(card, printed), printed.frame));
    p = glare(p, card.pointer, card.hover);
    p.color += vec3<f32>(0.05) * shine_at(p) * (1.0 - 0.85 * p.ink);
    return p;
}

// The band of light that crosses the card from corner to corner.
fn shine_at(p: Surface) -> f32 {
    let diag = dot(p.uv - 0.5, vec2<f32>(0.707, 0.707)) + p.look.x * 0.9 + p.look.y * 0.5;
    return smoothstep(0.38, 0.0, abs(diag));
}

// The foil alone.
fn lay(card: CardUniform, p_in: Surface) -> Surface {
    var p = p_in;
    var col = p.color;
    let window = window_at(card, p);
    let off_center = clamp(length(p.look) * 2.6, 0.0, 1.0);
    let shine = shine_at(p);
    let bands = card.bands;
    let density = card.density;
    var sparkle = vec3<f32>(0.0);

    switch card.pattern {
        case PILLARS: {
            // Vertical rainbow pillars over the art.
            let t = p.uv.x * 1.4 - p.uv.y * 0.35 + p.look.x * 2.5 + p.look.y * 0.8;
            let pillars = 0.5 + 0.5 * sin((p.uv.x + p.look.x * 0.6) * 42.0);
            let foil = sunpillar(t * bands) * mix(0.55, 1.0, pillars);
            let much = window * (0.30 + 0.60 * off_center) * (0.6 + 0.4 * shine);
            col = mix(col, color_dodge(col, foil * 0.5), much);
            col = mix(col, overlay(col, foil), much * 0.35);
            sparkle = glitter(p.s, p.look, 12.0 * density, 0.35, card.seed) * window;
        }
        case BRUSHED: {
            // Brushed metal, struck by one broad band of colour.
            let brushed = 0.5 + 0.5 * value_noise(vec2<f32>(p.s.x * 3.0, p.s.y * 90.0 * density));
            let foil = sunpillar(((p.uv.x + p.uv.y) * 0.9 + p.look.x * 2.2 - p.look.y * 1.2) * bands);
            let much = window * (0.35 + 0.55 * off_center);
            col = mix(col, color_dodge(col, foil * brushed * (0.30 + 0.45 * shine)), much);
            sparkle = glitter(p.s, p.look, 14.0 * density, 0.4, card.seed) * window * 0.8;
        }
        case COSMOS: {
            // Stars at several depths over a slow nebula.
            let n = fbm(p.s * 1.6 + p.look * 0.4 + 2.0 + p.time * 0.02);
            var nebula = mix(card.hue.rgb * 0.5, vec3<f32>(0.10, 0.55, 0.90), n);
            nebula = mix(nebula, vec3<f32>(1.0, 0.45, 0.75), smoothstep(0.5, 0.8, n));
            var sky = stars(p.s * 7.0 * density + p.look * 1.5, 0.16, p.time);
            sky += stars(p.s * 12.0 * density + p.look * 4.0 + 3.0, 0.14, p.time) * 0.8;
            let much = window * (0.45 + 0.45 * off_center);
            col = mix(col, screen(col, nebula * smoothstep(0.30, 0.75, n) * 0.7 + sky), much);
            let rainbow = sunpillar(p.uv.y * 1.2 * bands + p.look.y * 2.0 + p.look.x);
            col = mix(col, color_dodge(col, rainbow * 0.4), much * (0.3 + 0.7 * shine));
        }
        case RAINBOW: {
            // A pastel rainbow over a fine etching.
            let foil = sunpillar((p.uv.x * 0.8 + p.uv.y * 1.2) * 0.9 * bands + p.look.x * 2.0 + p.look.y * 1.5);
            let etch = 0.5 + 0.5 * sin((p.s.x - p.s.y) * 70.0 * density);
            let much = window * (0.40 + 0.45 * off_center);
            col = mix(col, color_dodge(col, foil * (0.40 + 0.12 * etch)), much);
            col = mix(col, overlay(col, foil), much * 0.3);
            sparkle = glitter(p.s, p.look, 13.0 * density, 0.6, card.seed) * window;
        }
        case DIAMONDS: {
            // Cut in diamonds, each catching the light on its own.
            let g = vec2<f32>(p.s.x + p.s.y, p.s.x - p.s.y) * 4.0 * density;
            let cell = floor(g);
            let f = fract(g);
            let facet = (hash22(cell) - 0.5) * 1.2;
            let catchlight = smoothstep(0.55, 0.0, distance(p.look * 1.5, facet));
            let edge = min(min(f.x, 1.0 - f.x), min(f.y, 1.0 - f.y));
            let foil = sunpillar(dot(cell, vec2<f32>(0.037, 0.061)) + p.look.x * 2.0 + p.look.y);
            let much = window * (0.45 + 0.5 * off_center);
            col = mix(col, color_dodge(col, foil * (0.18 + 0.50 * catchlight)), much);
            col *= mix(1.0, 0.86 + 0.14 * smoothstep(0.0, 0.08, edge), window);
            sparkle = glitter(p.s, p.look, 14.0 * density, 0.3, card.seed) * window * 0.7;
        }
        case GOLD: {
            // All turned to gold, finely etched.
            let lum = luma(col);
            var gold = mix(vec3<f32>(0.32, 0.20, 0.04), vec3<f32>(0.98, 0.80, 0.38), smoothstep(0.1, 0.9, lum));
            gold = mix(gold, vec3<f32>(1.0, 0.97, 0.82), smoothstep(0.8, 1.0, lum));
            let etch = 0.5 + 0.5 * sin((p.s.x + p.s.y) * 75.0 * density);
            col = mix(col, gold, window * 0.8) * mix(1.0, 0.9 + 0.1 * etch, window);
            sparkle = glitter(p.s, p.look, 14.0 * density, 0.5, card.seed) * vec3<f32>(1.0, 0.85, 0.5) * window;
        }
        default: {}
    }

    p.color = mix(p.color, col, card.foil);
    p.sparkle += sparkle * card.foil;
    return p;
}

// Bands of gold light over the card, `much` of them.
fn gild(p_in: Surface, much: f32) -> Surface {
    var p = p_in;
    if (much > 0.0) {
        let bands = pow(0.5 + 0.5 * sin((p.uv.x + p.uv.y) * 7.0 + p.look.x * 12.0 + p.look.y * 7.0), 5.0);
        p.color += vec3<f32>(1.0, 0.80, 0.42) * bands * 0.32 * much;
    }
    return p;
}

// A soft light that follows the pointer over the card.
fn glare(p_in: Surface, pointer: vec2<f32>, hover: f32) -> Surface {
    var p = p_in;
    let away = length((p.uv - pointer) * vec2<f32>(1.0, 1.3));
    let light = mix(vec3<f32>(0.95), vec3<f32>(0.38), smoothstep(0.05, 0.9, away));
    p.color = mix(p.color, overlay(p.color, light), 0.5 * hover * (1.0 - 0.85 * p.ink));
    return p;
}
