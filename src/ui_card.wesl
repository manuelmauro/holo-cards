// A card as a node of the UI. The node is a flat rectangle, larger than the
// card by its bleed; the shader finds where the ray through each pixel meets
// the tilted card, so its art, text and foil turn together while layout and
// touch stay the UI's.
//
//     @fragment
//     fn fragment(in: UiVertexOutput) -> @location(0) vec4<f32> {
//         var p = begin(in);
//         p.color = ...;
//         return finish(foil::apply(card, p));
//     }

import bevy_ui_render::ui_vertex_output::UiVertexOutput;
import package::{
    edge::{spend, trim},
    noise::hash22,
    shape::{fill, sd_round_box},
    surface::{CardUniform, Surface},
};

@group(1) @binding(0) var<uniform> card: CardUniform;
// The printed text, white on black; see `print.rs`.
@group(1) @binding(1) var text_texture: texture_2d<f32>;
@group(1) @binding(2) var text_sampler: sampler;

// The point of the card this pixel shows, with nothing drawn on it. Call it
// first: it takes derivatives, which need uniform control flow.
fn begin(in: UiVertexOutput) -> Surface {
    var p: Surface;
    let unit = card.design.x / card.size.x;
    p.half = card.size * unit * 0.5;

    // The ray from the eye through this pixel, to the card's plane.
    let eye = vec3<f32>(0.0, 0.0, 6.0 * p.half.y);
    let ray = vec3<f32>(flat_at(in), 0.0) - eye;
    let normal = cross(card.right.xyz, card.down.xyz);
    let hit = eye + ray * (-dot(eye, normal) / dot(ray, normal));
    p.q = vec2<f32>(dot(hit, card.right.xyz), dot(hit, card.down.xyz));

    p.aa = max(length(fwidth(p.q)), 0.0005);
    p.uv = p.q / (2.0 * p.half) + 0.5;
    p.s = p.q / p.half.y;
    let within = step(abs(p.q.x), p.half.x) * step(abs(p.q.y), p.half.y);
    // The text keeps its proportions whatever the card's.
    let at = clamp(p.q / card.design + 0.5, vec2<f32>(0.0), vec2<f32>(1.0));
    let text_uv = card.text_cell.xy + at * card.text_cell.zw;
    p.text = textureSample(text_texture, text_sampler, text_uv).r * within;
    p.outline = sd_round_box(p.q, p.half, card.radius);
    p.alpha = fill(p.outline, p.aa);

    // The view in the card's space, which is what makes the foil answer to
    // the card's pose; and some of its own, so that a card at rest isn't
    // seen dead on.
    let v = normalize(eye - hit);
    let own = hash22(vec2<f32>(card.seed + 0.5, 3.7)) - 0.5;
    p.look = -vec2<f32>(dot(v, card.right.xyz), dot(v, card.down.xyz))
        + (card.pointer - 0.5) * card.hover * 0.35
        + own * 0.22;
    let light = normalize(vec3<f32>(-0.30, -0.45, 1.0));
    p.glint = pow(max(dot(reflect(-v, normal), light), 0.0), 60.0);
    return p;
}

// Where the pixel is on the node, from its centre.
fn flat_at(in: UiVertexOutput) -> vec2<f32> {
    let unit = card.design.x / card.size.x;
    return (in.uv - 0.5) * (card.size + 2.0 * card.bleed) * unit;
}

// The colour on screen: the card, over its glow and its shadow.
fn finish(in: UiVertexOutput, p: Surface) -> vec4<f32> {
    var col = trim(card, p, p.color + p.sparkle * 1.4);
    col = spend(card, col + vec3<f32>(0.22) * p.glint);

    // Around the card; gone before the node ends.
    let end = max(card.bleed * card.design.x / card.size.x, 0.001);
    let reach = clamp(1.0 - max(p.outline, 0.0) / end, 0.0, 1.0);
    let glow = card.glow.a * reach * reach * reach;
    let below = flat_at(in) - vec2<f32>(0.0, 0.3 * end);
    let shadow = card.shadow
        * smoothstep(0.6 * end, -0.3 * end, sd_round_box(below, p.half, card.radius));
    let around = vec4<f32>(card.glow.rgb * glow, max(glow, shadow * (1.0 - glow)));

    // What is around is premultiplied.
    let a = p.alpha + around.a * (1.0 - p.alpha);
    let mixed = (col * p.alpha + around.rgb * (1.0 - p.alpha)) / max(a, 0.0001);
    return vec4<f32>(pow(clamp(mixed, vec3<f32>(0.0), vec3<f32>(1.0)), vec3<f32>(2.2)), a);
}
