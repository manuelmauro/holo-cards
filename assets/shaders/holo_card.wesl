// Holographic card shader.
//
// Draws a procedural card (frame, art window, "text") and layers foil effects
// over it the way pokemon-cards-css layers its gradients: rainbow "sunpillar"
// bands, glitter, shine bands and a glare, combined with colour-dodge / overlay
// blends. The CSS version moves its layers with the pointer; here they move
// with the real view direction in card space, plus a little pointer bias.
//
// Colours are worked out in sRGB (as CSS blend modes are) and converted to
// linear at the end.

import bevy_pbr::render::{
    mesh_view_bindings::{view, globals},
    forward_io::VertexOutput,
};

struct CardUniform {
    frame_color: vec4<f32>,
    sky_color: vec4<f32>,
    ground_color: vec4<f32>,
    card_right: vec4<f32>,
    card_up: vec4<f32>,
    pointer: vec2<f32>,
    hover: f32,
    seed: f32,
    variant: u32,
    dim: f32,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> card: CardUniform;

const CARD_SIZE: vec2<f32> = vec2<f32>(2.5, 3.5);
const HALF: vec2<f32> = vec2<f32>(1.25, 1.75);

const REGULAR_HOLO: u32 = 0u;
const REVERSE_HOLO: u32 = 1u;
const COSMOS: u32 = 2u;
const RAINBOW_RARE: u32 = 3u;
const SECRET_GOLD: u32 = 4u;
const RADIANT: u32 = 5u;
const BACK: u32 = 100u;

// Art window, in card units (y down).
const ART_CENTER: vec2<f32> = vec2<f32>(0.0, -0.62);
const ART_HALF: vec2<f32> = vec2<f32>(1.06, 0.74);

// ---------------------------------------------------------------------------
// Utilities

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
    for (var i = 0; i < 5; i++) {
        sum += amp * value_noise(p);
        p = p * 2.03 + vec2<f32>(1.7, 9.2);
        amp *= 0.5;
    }
    return sum;
}

fn sd_round_box(p: vec2<f32>, half: vec2<f32>, r: f32) -> f32 {
    let q = abs(p) - half + r;
    return length(max(q, vec2<f32>(0.0))) + min(max(q.x, q.y), 0.0) - r;
}

fn sd_circle(p: vec2<f32>, r: f32) -> f32 {
    return length(p) - r;
}

// Five-pointed star (Inigo Quilez), pointing up in y-down coordinates.
fn sd_star5(p_in: vec2<f32>, r: f32, rf: f32) -> f32 {
    let k1 = vec2<f32>(0.809016994375, -0.587785252292);
    let k2 = vec2<f32>(-k1.x, k1.y);
    var p = vec2<f32>(abs(p_in.x), -p_in.y);
    p -= 2.0 * max(dot(k1, p), 0.0) * k1;
    p -= 2.0 * max(dot(k2, p), 0.0) * k2;
    p.x = abs(p.x);
    p.y -= r;
    let ba = rf * vec2<f32>(-k1.y, k1.x) - vec2<f32>(0.0, 1.0);
    let h = clamp(dot(p, ba) / dot(ba, ba), 0.0, r);
    return length(p - ba * h) * sign(p.y * ba.x - p.x * ba.y);
}

fn smin(a: f32, b: f32, k: f32) -> f32 {
    let h = clamp(0.5 + 0.5 * (b - a) / k, 0.0, 1.0);
    return mix(b, a, h) - k * h * (1.0 - h);
}

// Anti-aliased fill of a signed distance.
fn fill(d: f32, aa: f32) -> f32 {
    return clamp(0.5 - d / aa, 0.0, 1.0);
}

fn luma(c: vec3<f32>) -> f32 {
    return dot(c, vec3<f32>(0.299, 0.587, 0.114));
}

fn hsv(h: f32, s: f32, v: f32) -> vec3<f32> {
    let k = vec3<f32>(1.0, 2.0 / 3.0, 1.0 / 3.0);
    let p = abs(fract(vec3<f32>(h) + k) * 6.0 - 3.0);
    return v * mix(vec3<f32>(1.0), clamp(p - 1.0, vec3<f32>(0.0), vec3<f32>(1.0)), s);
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

// ---------------------------------------------------------------------------
// The printed card

struct Layout {
    color: vec3<f32>,
    alpha: f32,
    // Inside the art window.
    art: f32,
    // The outer coloured border.
    frame: f32,
    // Printed text and symbols, which foil should not wash out.
    ink: f32,
}

// The card's coverage. The outline gets a slightly wider ramp than other
// shapes and is inset so the ramp lies entirely inside the quad (the quad's
// own edge is hard): that keeps tilted edges smooth without MSAA.
fn card_alpha(q: vec2<f32>, aa: f32) -> f32 {
    let ramp = aa * 1.6;
    return fill(sd_round_box(q, HALF - vec2<f32>(0.5 * ramp), 0.13), ramp);
}

// A line of fake text: glyph-sized bars with word gaps. `y` is the baseline.
fn text_line(q: vec2<f32>, x0: f32, y: f32, width: f32, h: f32, seed: f32, aa: f32) -> f32 {
    let lx = q.x - x0;
    let ly = q.y - y + h * 0.5;
    if (lx < 0.0 || lx > width || abs(ly) > h * 0.5) {
        return 0.0;
    }
    let pitch = h * 0.5;
    let cell = floor(lx / pitch);
    if (hash21(vec2<f32>(cell, seed)) < 0.15 || (cell + 1.0) * pitch > width) {
        return 0.0;
    }
    // Mostly x-height letters with the odd ascender.
    let gh = h * select(0.62, 0.95, hash21(vec2<f32>(cell + 11.0, seed)) > 0.82);
    let fx = (fract(lx / pitch) - 0.5) * pitch;
    let d = sd_round_box(vec2<f32>(fx, ly - (h - gh) * 0.5), vec2<f32>(pitch * 0.3, gh * 0.5), pitch * 0.2);
    return fill(d, aa);
}

// A type symbol: coloured disc with a star. `protect` collects the printed
// areas foil should not wash out.
fn energy_symbol(q: vec2<f32>, center: vec2<f32>, r: f32, color: vec3<f32>, col: ptr<function, vec3<f32>>, protect: ptr<function, f32>, aa: f32) {
    let p = q - center;
    if (sd_circle(p, r * 1.15) > aa) {
        return;
    }
    let disc = fill(sd_circle(p, r), aa);
    let rim = fill(abs(sd_circle(p, r)) - r * 0.12, aa);
    let mark = fill(sd_star5(p, r * 0.55, 0.45), aa);
    var c = mix(color, vec3<f32>(1.0), mark * 0.9);
    c = mix(c, vec3<f32>(0.15), rim);
    *col = mix(*col, c, disc);
    *protect = max(*protect, disc);
}

// The illustration, with layers drawn at different depths for parallax.
fn art(p: vec2<f32>, look: vec2<f32>, aa: f32) -> vec3<f32> {
    let seed = card.seed;
    let sky = card.sky_color.rgb;
    let ground = card.ground_color.rgb;

    // Sky (farthest).
    let ps = p + look * 0.10;
    var c = mix(sky * 1.1, mix(sky, ground, 0.5), smoothstep(-0.8, 0.4, ps.y));
    let sun_pos = vec2<f32>(0.55, -0.40);
    let sun_d = length(ps - sun_pos);
    c = mix(c, vec3<f32>(1.0, 0.97, 0.85), fill(sun_d - 0.17, aa));
    c += vec3<f32>(1.0, 0.9, 0.7) * 0.25 * exp(-sun_d * 4.0);

    // Far hills.
    let pf = p + look * 0.06;
    let ridge_far = 0.05 + 0.10 * sin(pf.x * 2.6 + seed) + 0.05 * sin(pf.x * 6.1 + seed * 3.0);
    c = mix(c, mix(ground, sky, 0.35), fill(ridge_far - pf.y, aa));

    // Near ground.
    let pn = p + look * 0.03;
    let ridge_near = 0.38 + 0.07 * sin(pn.x * 3.7 + seed * 2.0);
    c = mix(c, ground * 0.85, fill(ridge_near - pn.y, aa));

    // The creature (nearest, moves against the background).
    let pc = p - look * 0.03 - vec2<f32>(0.0, 0.08);
    let hue = fract(seed * 0.173 + 0.05);
    let body_color = hsv(hue, 0.55, 0.98);
    let body = sd_circle(pc - vec2<f32>(0.0, 0.12), 0.30);
    let head = sd_circle(pc - vec2<f32>(0.0, -0.22), 0.23);
    let ear_l = sd_circle((pc - vec2<f32>(-0.17, -0.42)) * vec2<f32>(1.6, 0.8), 0.09);
    let ear_r = sd_circle((pc - vec2<f32>(0.17, -0.42)) * vec2<f32>(1.6, 0.8), 0.09);
    let tail = sd_circle(pc - vec2<f32>(0.33, 0.20) + vec2<f32>(0.0, 0.05 * sin(globals.time * 2.0)), 0.09);
    var d = smin(body, head, 0.08);
    d = smin(d, min(ear_l, ear_r), 0.05);
    d = smin(d, tail, 0.05);

    // Ground shadow.
    let shadow = exp(-pow(length((pc - vec2<f32>(0.0, 0.43)) * vec2<f32>(1.0, 4.5)) * 2.6, 2.0));
    c *= 1.0 - 0.35 * shadow;

    // Everything below draws the creature; skip pixels well away from it.
    if (length(pc - vec2<f32>(0.05, 0.0)) > 0.66) {
        return c;
    }

    let light = clamp(0.75 + 1.1 * dot(normalize(pc - vec2<f32>(0.0, -0.05) + vec2<f32>(0.0001)), vec2<f32>(-0.6, -0.8)) * smoothstep(-0.3, 0.0, d), 0.6, 1.15);
    var creature = body_color * light;
    let belly = fill(sd_circle((pc - vec2<f32>(0.0, 0.16)) * vec2<f32>(1.0, 0.8), 0.17), aa);
    creature = mix(creature, mix(body_color, vec3<f32>(1.0), 0.6), belly);
    // Eyes.
    let eye_l = pc - vec2<f32>(-0.085, -0.24);
    let eye_r = pc - vec2<f32>(0.085, -0.24);
    let eyes = max(fill(sd_circle(eye_l, 0.04), aa), fill(sd_circle(eye_r, 0.04), aa));
    let glint = max(fill(sd_circle(eye_l - vec2<f32>(-0.012, -0.014), 0.013), aa),
                    fill(sd_circle(eye_r - vec2<f32>(-0.012, -0.014), 0.013), aa));
    creature = mix(creature, vec3<f32>(0.08), eyes);
    creature = mix(creature, vec3<f32>(1.0), glint);
    // Cheeks.
    let cheeks = max(fill(sd_circle(pc - vec2<f32>(-0.15, -0.16), 0.035), aa),
                     fill(sd_circle(pc - vec2<f32>(0.15, -0.16), 0.035), aa));
    creature = mix(creature, vec3<f32>(1.0, 0.45, 0.45), cheeks * 0.8);

    let outline = fill(abs(d) - 0.012, aa);
    c = mix(c, creature, fill(d, aa));
    c = mix(c, vec3<f32>(0.12, 0.08, 0.1), outline);
    return c;
}

fn front_layout(q: vec2<f32>, look: vec2<f32>, aa: f32) -> Layout {
    var l: Layout;
    let frame_color = card.frame_color.rgb;
    let seed = card.seed;

    l.alpha = card_alpha(q, aa);

    // Border.
    let d_body = sd_round_box(q, HALF - vec2<f32>(0.11), 0.07);
    l.frame = 1.0 - fill(d_body, aa);
    let frame_shade = frame_color * (0.92 + 0.12 * (0.5 - q.y / CARD_SIZE.y));

    // Card body: paper tinted towards the card's colours.
    let paper = mix(vec3<f32>(0.96, 0.93, 0.86), card.sky_color.rgb, 0.22);
    var col = mix(paper * 1.02, paper * 0.9, smoothstep(-1.7, 1.7, q.y));
    col = mix(col, frame_shade, l.frame);

    var ink = 0.0;
    var symbols = 0.0;
    let ink_color = vec3<f32>(0.13, 0.12, 0.14);

    // Each part of the layout only runs for the pixels in its horizontal band,
    // so a pixel pays for one or two parts instead of all of them.

    // Name bar: name on the left, HP and type symbol on the right.
    if (q.y < -1.3) {
        let name = text_line(q, -1.04, -1.44, 1.0, 0.13, seed, aa);
        let hp = text_line(q, 0.45, -1.44, 0.34, 0.11, seed + 3.0, aa);
        ink = max(ink, max(name, hp));
        energy_symbol(q, vec2<f32>(0.98, -1.50), 0.085, hsv(fract(seed * 0.173 + 0.05), 0.75, 0.9), &col, &symbols, aa);
    }

    // Art window and its metallic inner frame.
    let pa = q - ART_CENTER;
    let d_art = sd_round_box(pa, ART_HALF, 0.02);
    let metal = mix(vec3<f32>(0.62, 0.62, 0.66), vec3<f32>(0.98, 0.97, 0.92), 0.5 + 0.5 * sin(q.x * 3.0 + q.y * 2.0));
    l.art = 0.0;
    if (d_art < 0.04 + aa) {
        let window_frame = fill(d_art - 0.04, aa) - fill(d_art, aa);
        l.art = fill(d_art, aa);
        col = mix(col, metal, window_frame);
        if (l.art > 0.0) {
            col = mix(col, art(pa, look, aa), l.art);
        }
    }

    // Info strip under the art.
    if (abs(q.y - 0.215) < 0.1) {
        let strip = fill(sd_round_box(q - vec2<f32>(0.0, 0.215), vec2<f32>(0.92, 0.045), 0.04), aa);
        col = mix(col, mix(frame_color, metal, 0.5), strip);
        ink = max(ink, text_line(q, -0.75, 0.24, 1.5, 0.05, seed + 5.0, aa));
    }

    // Two attacks: cost, name, damage, description.
    let attack_color = hsv(fract(seed * 0.173 + 0.05), 0.75, 0.9);
    for (var a = 0; a < 2; a++) {
        let y = 0.52 + f32(a) * 0.52;
        if (q.y < y - 0.12 || q.y > y + 0.23) {
            continue;
        }
        energy_symbol(q, vec2<f32>(-0.98, y), 0.075, attack_color, &col, &symbols, aa);
        if (a == 1) {
            energy_symbol(q, vec2<f32>(-0.80, y), 0.075, vec3<f32>(0.85, 0.85, 0.82), &col, &symbols, aa);
        }
        let s = seed + f32(a) * 17.0;
        ink = max(ink, text_line(q, -0.55, y + 0.06, 0.95, 0.13, s, aa));
        ink = max(ink, text_line(q, 0.72, y + 0.07, 0.3, 0.16, s + 1.0, aa));
        ink = max(ink, text_line(q, -1.0, y + 0.20, 2.0, 0.055, s + 2.0, aa));
    }

    // Divider, weakness / resistance / retreat, flavour text.
    if (q.y > 1.2) {
        let divider = fill(abs(q.y - 1.25) - 0.006, aa) * step(abs(q.x), 1.02);
        ink = max(ink, divider * 0.6);
        ink = max(ink, text_line(q, -1.0, 1.36, 0.3, 0.05, seed + 7.0, aa));
        ink = max(ink, text_line(q, -0.2, 1.36, 0.3, 0.05, seed + 8.0, aa));
        ink = max(ink, text_line(q, 0.6, 1.36, 0.3, 0.05, seed + 9.0, aa));
        ink = max(ink, text_line(q, -0.1, 1.48, 1.1, 0.045, seed + 10.0, aa) * 0.8);
        ink = max(ink, text_line(q, -0.1, 1.55, 0.8, 0.045, seed + 11.0, aa) * 0.8);
    }
    col = mix(col, ink_color, ink * (1.0 - l.frame));

    l.color = col;
    l.ink = max(ink * (1.0 - l.frame), symbols);
    return l;
}

// ---------------------------------------------------------------------------
// Foil layers

// Sparkling flakes. Each flake has a random facet and lights up when the view
// lines up with it, so different flakes catch the light as the card moves.
fn glitter(q: vec2<f32>, look: vec2<f32>, density: f32, coverage: f32, aa: f32) -> vec3<f32> {
    let g = q * density;
    let cell = floor(g);
    let h = hash22(cell + card.seed * 7.0);
    if (hash21(cell * 1.31 + 4.2) > coverage) {
        return vec3<f32>(0.0);
    }
    let facet = (h - 0.5) * 1.3;
    let catchlight = smoothstep(0.16, 0.0, distance(look * 1.6, facet));
    let f = fract(g) - 0.5 - (hash22(cell + 9.1) - 0.5) * 0.5;
    // A small four-pointed star.
    let star = max(0.0, 1.0 - length(f) * 4.0) + max(0.0, 1.0 - abs(f.x) * 14.0 - abs(f.y) * 2.5) * 0.6
             + max(0.0, 1.0 - abs(f.y) * 14.0 - abs(f.x) * 2.5) * 0.6;
    return sunpillar(h.x * 2.0 + look.x) * star * catchlight;
}

// One layer of parallax stars for the cosmos foil.
fn star_layer(p: vec2<f32>, size: f32) -> f32 {
    let cell = floor(p);
    let h = hash22(cell);
    if (h.x > 0.35) {
        return 0.0;
    }
    let f = fract(p) - 0.5 - (h - 0.5) * 0.6;
    let twinkle = 0.6 + 0.4 * sin(globals.time * (1.0 + h.y * 3.0) + h.x * 40.0);
    return smoothstep(size, 0.0, length(f)) * twinkle;
}

// The glare: a soft light that follows the pointer (overlay blend in CSS).
fn apply_glare(col: vec3<f32>, uv: vec2<f32>, strength: f32) -> vec3<f32> {
    let d = length((uv - card.pointer) * CARD_SIZE) / 2.4;
    let glare = mix(vec3<f32>(1.0), vec3<f32>(0.35), smoothstep(0.1, 0.9, d));
    return mix(col, overlay(col, glare), strength);
}

// ---------------------------------------------------------------------------

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let uv = in.uv;
    let q = (uv - 0.5) * CARD_SIZE;
    // Derivatives up front, while control flow is still uniform.
    let aa = max(length(fwidth(q)), 0.0005) * 1.2;
    let t = globals.time;

    // View direction in card space (x right, y down). This is what makes the
    // foil respond to the 3D pose of the card.
    let v = normalize(view.world_position - in.world_position.xyz);
    let view_card = vec2<f32>(dot(v, card.card_right.xyz), -dot(v, card.card_up.xyz));
    let pointer_offset = (card.pointer - 0.5) * card.hover;
    let look = -view_card + pointer_offset * 0.35;
    // How far from "straight on" we are, like --pointer-from-center in CSS.
    let off_center = clamp(length(look) * 2.6, 0.0, 1.0);

    var col: vec3<f32>;
    var alpha: f32;
    var sparkle = vec3<f32>(0.0);

    if (card.variant == BACK) {
        alpha = card_alpha(q, aa);
        let border = 1.0 - fill(sd_round_box(q, HALF - vec2<f32>(0.14), 0.06), aa);
        let r = length(q / HALF);
        let angle = atan2(q.y, q.x);
        let swirl = 0.5 + 0.5 * sin(angle * 5.0 + r * 9.0 - t * 0.4);
        var c = mix(vec3<f32>(0.05, 0.12, 0.42), vec3<f32>(0.12, 0.32, 0.80), swirl * (1.0 - r * 0.5));
        c = mix(c, vec3<f32>(0.03, 0.06, 0.22), smoothstep(0.4, 1.2, r));
        // Emblem: a gold star in a ring.
        let ring = abs(sd_circle(q, 0.62)) - 0.05;
        let star = sd_star5(q, 0.48, 0.45);
        let gold = mix(vec3<f32>(0.75, 0.52, 0.15), vec3<f32>(1.0, 0.9, 0.55), 0.5 + 0.5 * sin(q.x * 4.0 - q.y * 3.0 + look.x * 8.0));
        c = mix(c, gold, fill(min(ring, star), aa));
        c = mix(c, vec3<f32>(0.08, 0.06, 0.04), fill(abs(min(ring, star)) - 0.008, aa));
        c = mix(c, vec3<f32>(0.10, 0.20, 0.55), border);
        // A light metallic sheen moving with the angle.
        let sheen = smoothstep(0.3, 0.0, abs(dot(uv - 0.5, vec2<f32>(0.7, 0.7)) + look.x * 1.2 + look.y * 0.6));
        col = c + vec3<f32>(0.25) * sheen;
    } else {
        let l = front_layout(q, look, aa);
        col = l.color;
        alpha = l.alpha;
        let diag = dot(uv - 0.5, vec2<f32>(0.707, 0.707)) + look.x * 0.9 + look.y * 0.5;
        let shine = smoothstep(0.38, 0.0, abs(diag));

        switch card.variant {
            case REGULAR_HOLO: {
                // Vertical rainbow pillars over the art only.
                if (l.art <= 0.0) {
                    break;
                }
                let tt = uv.x * 1.4 - uv.y * 0.35 + look.x * 2.5 + look.y * 0.8;
                var foil = sunpillar(tt * 2.0);
                let pillars = 0.5 + 0.5 * sin((uv.x + look.x * 0.6) * 55.0);
                foil *= mix(0.55, 1.0, pillars);
                let strength = l.art * (0.35 + 0.65 * off_center) * (0.6 + 0.4 * shine);
                col = mix(col, color_dodge(col, foil * 0.5), strength);
                col = mix(col, overlay(col, foil), strength * 0.35);
                sparkle = glitter(q, look, 22.0, 0.35, aa) * l.art * 0.8;
            }
            case REVERSE_HOLO: {
                // Foil everywhere except the art window.
                let mask = alpha * (1.0 - l.art) * (1.0 - 0.8 * l.ink);
                let tt = (uv.x + uv.y) * 1.1 + look.x * 2.2 - look.y * 1.2;
                let foil = sunpillar(tt * 1.6);
                let metal = mix(col, vec3<f32>(luma(col)) * vec3<f32>(0.92, 0.95, 1.0), 0.5);
                col = mix(col, metal, mask * 0.6);
                col = mix(col, color_dodge(col, foil * (0.3 + 0.35 * shine)), mask * (0.4 + 0.6 * off_center));
                if (mask > 0.0) {
                    sparkle = glitter(q, look, 30.0, 0.5, aa) * mask;
                }
            }
            case COSMOS: {
                // Nebula and parallax stars blended into the art.
                if (l.art <= 0.0) {
                    break;
                }
                let pa = q - ART_CENTER;
                let neb_p = pa * 1.6 + look * 0.4;
                let n1 = fbm(neb_p + card.seed);
                let n2 = fbm(neb_p * 1.7 - card.seed + t * 0.03);
                var nebula = mix(vec3<f32>(0.35, 0.10, 0.60), vec3<f32>(0.10, 0.55, 0.90), n2);
                nebula = mix(nebula, vec3<f32>(1.0, 0.45, 0.75), smoothstep(0.55, 0.8, n1));
                nebula *= smoothstep(0.3, 0.75, n1 + n2 * 0.3);
                var stars = 0.0;
                stars += star_layer(pa * 9.0 + look * 1.5, 0.16);
                stars += star_layer(pa * 16.0 + look * 4.0 + 3.0, 0.14) * 0.8;
                stars += star_layer(pa * 28.0 + look * 9.0 + 7.0, 0.12) * 0.6;
                let cosmos = nebula + vec3<f32>(stars);
                let strength = l.art * (0.55 + 0.45 * off_center);
                col = mix(col, screen(col, cosmos), strength);
                let rainbow = sunpillar(uv.y * 1.5 + look.y * 2.0 + look.x);
                col = mix(col, color_dodge(col, rainbow * 0.3), strength * 0.5 * shine);
                sparkle = vec3<f32>(stars) * l.art * 0.6;
            }
            case RAINBOW_RARE: {
                // Pastel rainbow over the whole card with a fine etched texture.
                let mask = alpha * (1.0 - 0.6 * l.ink);
                col = mix(col, vec3<f32>(luma(col)) * 0.8 + 0.2, 0.35 * mask);
                let tt = (uv.x * 0.8 + uv.y * 1.2) * 1.3 + look.x * 2.0 + look.y * 1.5;
                let foil = sunpillar(tt);
                let etch = 0.5 + 0.5 * sin((q.x - q.y) * 160.0);
                col = mix(col, color_dodge(col, foil * (0.45 + 0.1 * etch)), mask * (0.6 + 0.4 * off_center));
                col = mix(col, overlay(col, foil), mask * 0.25);
                sparkle = glitter(q, look, 26.0, 0.6, aa) * mask * 1.2;
            }
            case SECRET_GOLD: {
                // Everything turned to gold, with diagonal shine bands.
                let mask = alpha * (1.0 - 0.7 * l.ink);
                let lum = luma(col);
                var gold = mix(vec3<f32>(0.32, 0.20, 0.04), vec3<f32>(0.98, 0.80, 0.38), smoothstep(0.1, 0.9, lum));
                gold = mix(gold, vec3<f32>(1.0, 0.97, 0.82), smoothstep(0.8, 1.0, lum));
                col = mix(col, gold, mask * 0.8);
                let bands = pow(0.5 + 0.5 * sin((uv.x + uv.y) * 9.0 + look.x * 12.0 + look.y * 7.0), 5.0);
                col += vec3<f32>(1.0, 0.85, 0.5) * bands * 0.35 * mask;
                let etch = 0.5 + 0.5 * sin((q.x + q.y) * 140.0);
                col *= mix(1.0, 0.9 + 0.1 * etch, mask);
                sparkle = glitter(q, look, 26.0, 0.5, aa) * vec3<f32>(1.0, 0.85, 0.5) * mask;
            }
            case RADIANT: {
                // Criss-cross diamond foil; each diamond catches light on its own.
                let mask = alpha * (1.0 - 0.75 * l.ink);
                let k = 7.0;
                let g = vec2<f32>(q.x + q.y, q.x - q.y) * k;
                let cell = floor(g);
                let f = fract(g);
                let facet = (hash22(cell) - 0.5) * 1.2;
                let catchlight = smoothstep(0.55, 0.0, distance(look * 1.5, facet));
                let edge = min(min(f.x, 1.0 - f.x), min(f.y, 1.0 - f.y));
                let groove = smoothstep(0.0, 0.08, edge);
                let foil = sunpillar(dot(cell, vec2<f32>(0.021, 0.034)) + look.x * 2.0 + look.y);
                col = mix(col, color_dodge(col, foil * (0.25 + 0.5 * catchlight)), mask * (0.5 + 0.5 * off_center));
                col *= mix(1.0, 0.82 + 0.18 * groove, mask);
                sparkle = glitter(q, look, 30.0, 0.3, aa) * mask * 0.7;
            }
            default: {}
        }
    }

    // Glare follows the pointer while hovered.
    col = apply_glare(col, uv, 0.55 * card.hover);

    // Gentle shading and a specular glint from a light above-left of the
    // camera; the glint slides across the card as it tilts.
    let n = normalize(in.world_normal);
    let light_dir = normalize(vec3<f32>(-0.35, 0.45, 1.0));
    col *= 0.88 + 0.12 * max(dot(n, light_dir), 0.0);
    let spec = pow(max(dot(reflect(-v, n), light_dir), 0.0), 60.0);

    col *= 1.0 - 0.55 * card.dim;
    var linear = pow(clamp(col, vec3<f32>(0.0), vec3<f32>(1.0)), vec3<f32>(2.2));
    // Highlights go above 1 so the bloom picks them up.
    linear += pow(sparkle, vec3<f32>(2.2)) * 2.5 * (1.0 - card.dim);
    linear += vec3<f32>(spec) * 0.35 * (1.0 - card.dim);
    return vec4<f32>(linear, alpha);
}
