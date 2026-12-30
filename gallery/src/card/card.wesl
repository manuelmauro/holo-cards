// The gallery's cards: a procedural creature in a landscape, in the frame of
// a trading card. The text, the foils and the way the card is seen are
// `holo_cards`'.
//
// Drawn in units of a hundredth of the card's layout: 2.5 across, 3.5 high.

import bevy_pbr::render::forward_io::VertexOutput;
import holo_cards::{
    blend::luma,
    foil,
    mesh_card::{begin, card, finish},
    shape::{fill, sd_round_box},
    surface::Surface,
};

// Must match `Paint` in `mod.rs`.
struct Paint {
    frame_color: vec4<f32>,
    sky_color: vec4<f32>,
    ground_color: vec4<f32>,
    // Varies the art between cards.
    seed: f32,
    // Darkens cards pushed into the background while another is inspected.
    dim: f32,
    back: u32,
    // How much of the card's own colour the foil takes away first.
    fade: f32,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(3) var<uniform> paint: Paint;

const UNIT: f32 = 100.0;
const HALF: vec2<f32> = vec2<f32>(1.25, 1.75);

// The layout's areas, in the order of `REGIONS` in `content.rs`.
const ART: u32 = 0u;
const INFO: u32 = 1u;
const DIVIDER: u32 = 2u;
const TYPE: u32 = 3u;
const COST: u32 = 4u;

// ---------------------------------------------------------------------------
// Utilities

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

fn hsv(h: f32, s: f32, v: f32) -> vec3<f32> {
    let k = vec3<f32>(1.0, 2.0 / 3.0, 1.0 / 3.0);
    let p = abs(fract(vec3<f32>(h) + k) * 6.0 - 3.0);
    return v * mix(vec3<f32>(1.0), clamp(p - 1.0, vec3<f32>(0.0), vec3<f32>(1.0)), s);
}

// ---------------------------------------------------------------------------
// The printed card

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
fn art(p: vec2<f32>, look: vec2<f32>, aa: f32, time: f32) -> vec3<f32> {
    let seed = paint.seed;
    let sky = paint.sky_color.rgb;
    let ground = paint.ground_color.rgb;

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
    let tail = sd_circle(pc - vec2<f32>(0.33, 0.20) + vec2<f32>(0.0, 0.05 * sin(time * 2.0)), 0.09);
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

// One of the layout's areas, in the art's units.
fn region(i: u32) -> vec4<f32> {
    return card.regions[i] / UNIT;
}

fn front(p_in: Surface) -> Surface {
    var p = p_in;
    let q = p.q / UNIT;
    let aa = p.aa / UNIT;
    let frame_color = paint.frame_color.rgb;

    // Border.
    p.frame = 1.0 - fill(sd_round_box(q, HALF - vec2<f32>(0.11), 0.07), aa);
    let frame_shade = frame_color * (0.92 + 0.12 * (0.5 - q.y / 3.5));

    // Card body: paper tinted towards the card's colours.
    let paper = mix(vec3<f32>(0.96, 0.93, 0.86), paint.sky_color.rgb, 0.22);
    var col = mix(paper * 1.02, paper * 0.9, smoothstep(-1.7, 1.7, q.y));
    col = mix(col, frame_shade, p.frame);
    var ink = p.text;
    var symbols = 0.0;

    // Each part of the layout only runs for the pixels near it, so a pixel
    // pays for one or two parts instead of all of them.

    // The type symbol, after the HP.
    let type_color = hsv(fract(paint.seed * 0.173 + 0.05), 0.75, 0.9);
    let kind = region(TYPE);
    energy_symbol(q, kind.xy, kind.z, type_color, &col, &symbols, aa);

    // Art window and its metallic inner frame.
    let window = region(ART);
    let pa = q - window.xy;
    let d_art = sd_round_box(pa, window.zw, 0.02);
    let metal = mix(vec3<f32>(0.62, 0.62, 0.66), vec3<f32>(0.98, 0.97, 0.92), 0.5 + 0.5 * sin(q.x * 3.0 + q.y * 2.0));
    if (d_art < 0.04 + aa) {
        p.art = fill(d_art, aa);
        col = mix(col, metal, fill(d_art - 0.04, aa) - p.art);
        if (p.art > 0.0) {
            col = mix(col, art(pa, p.look, aa, p.time), p.art);
        }
    }

    // Info strip under the art.
    let info = region(INFO);
    let strip = fill(sd_round_box(q - info.xy, info.zw + vec2<f32>(0.02, 0.0), 0.04), aa);
    col = mix(col, mix(frame_color, metal, 0.5), strip);

    // Energy costs: one for the first attack, two for the second.
    for (var i = 0u; i < 3u; i++) {
        let cost = region(COST + i);
        let color = select(type_color, vec3<f32>(0.85, 0.85, 0.82), i == 2u);
        energy_symbol(q, cost.xy, cost.z, color, &col, &symbols, aa);
    }

    // Divider above weakness / resistance / retreat.
    let divider = region(DIVIDER);
    let line = fill(abs(q.y - divider.y) - divider.w, aa) * step(abs(q.x), divider.z);
    ink = max(ink, line * 0.6) * (1.0 - p.frame);

    p.color = mix(col, vec3<f32>(0.13, 0.12, 0.14), ink);
    p.ink = max(ink, symbols);
    // Some foils are laid on a paler print.
    let pale = vec3<f32>(luma(p.color)) * 0.8 + 0.2;
    p.color = mix(p.color, pale, paint.fade * (1.0 - 0.6 * p.ink) * select(1.0, 1.0 - p.art, card.reach == 2u));
    return p;
}

fn back(p_in: Surface) -> Surface {
    var p = p_in;
    let q = p.q / UNIT;
    let aa = p.aa / UNIT;
    let border = 1.0 - fill(sd_round_box(q, HALF - vec2<f32>(0.14), 0.06), aa);
    let r = length(q / HALF);
    let swirl = 0.5 + 0.5 * sin(atan2(q.y, q.x) * 5.0 + r * 9.0 - p.time * 0.4);
    var c = mix(vec3<f32>(0.05, 0.12, 0.42), vec3<f32>(0.12, 0.32, 0.80), swirl * (1.0 - r * 0.5));
    c = mix(c, vec3<f32>(0.03, 0.06, 0.22), smoothstep(0.4, 1.2, r));
    // Emblem: a gold star in a ring.
    let ring = abs(sd_circle(q, 0.62)) - 0.05;
    let star = sd_star5(q, 0.48, 0.45);
    let gold = mix(vec3<f32>(0.75, 0.52, 0.15), vec3<f32>(1.0, 0.9, 0.55), 0.5 + 0.5 * sin(q.x * 4.0 - q.y * 3.0 + p.look.x * 8.0));
    c = mix(c, gold, fill(min(ring, star), aa));
    c = mix(c, vec3<f32>(0.08, 0.06, 0.04), fill(abs(min(ring, star)) - 0.008, aa));
    c = mix(c, vec3<f32>(0.10, 0.20, 0.55), border);
    // A light metallic sheen moving with the angle.
    let sheen = smoothstep(0.3, 0.0, abs(dot(p.uv - 0.5, vec2<f32>(0.7, 0.7)) + p.look.x * 1.2 + p.look.y * 0.6));
    p.color = c + vec3<f32>(0.25) * sheen;
    return p;
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    var p = begin(in);
    if (paint.back == 1u) {
        p = foil::glare(back(p), card.pointer, card.hover);
    } else {
        p = foil::apply(card, front(p));
    }
    p.color *= 1.0 - 0.55 * paint.dim;
    p.sparkle *= 1.0 - paint.dim;
    p.glint *= 1.0 - paint.dim;
    return finish(in, p);
}
