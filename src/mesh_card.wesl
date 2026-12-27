// A card as a mesh in a 3D scene: a rectangle whose UVs run from its top
// left. The foil answers to the direction the camera really sees it from.
//
//     @fragment
//     fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
//         var p = begin(in);
//         p.color = ...;
//         return finish(in, foil::apply(card, p));
//     }

import bevy_pbr::render::{
    forward_io::VertexOutput,
    mesh_view_bindings::{globals, view},
};
import package::{
    edge::{spend, trim},
    shape::{fill, sd_round_box},
    surface::{CardUniform, Surface},
};

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> card: CardUniform;
// The printed text, white on black; see `print.rs`.
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var text_texture: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(2) var text_sampler: sampler;

// Above and to the left of the camera.
const LIGHT: vec3<f32> = vec3<f32>(-0.35, 0.45, 1.0);

// The point of the card this pixel shows, with nothing drawn on it. Call it
// first: it takes derivatives, which need uniform control flow.
fn begin(in: VertexOutput) -> Surface {
    var p: Surface;
    p.uv = in.uv;
    p.half = card.design * 0.5;
    p.q = (in.uv - 0.5) * card.design;
    p.s = p.q / p.half.y;
    p.aa = max(length(fwidth(p.q)), 0.00001) * 1.2;
    p.time = globals.time;
    let text_uv = card.text_cell.xy + in.uv * card.text_cell.zw;
    p.text = textureSample(text_texture, text_sampler, text_uv).r;

    // The outline has a wider ramp than other shapes, inside the mesh, whose
    // own edge is hard: tilted edges are smooth without MSAA.
    let ramp = p.aa * 1.6;
    p.outline = sd_round_box(p.q, p.half - 0.5 * ramp, card.radius);
    p.alpha = fill(p.outline, ramp);

    let v = normalize(view.world_position - in.world_position.xyz);
    p.look = -vec2<f32>(dot(v, card.right.xyz), dot(v, card.down.xyz))
        + (card.pointer - 0.5) * card.hover * 0.35;
    let n = normalize(in.world_normal);
    p.glint = pow(max(dot(reflect(-v, n), normalize(LIGHT)), 0.0), 60.0);
    return p;
}

// The colour on screen. What sparkles is brighter than 1, for bloom.
fn finish(in: VertexOutput, p: Surface) -> vec4<f32> {
    let n = normalize(in.world_normal);
    var col = trim(card, p, p.color);
    col = spend(card, col) * (0.88 + 0.12 * max(dot(n, normalize(LIGHT)), 0.0));
    var light = pow(clamp(col, vec3<f32>(0.0), vec3<f32>(1.0)), vec3<f32>(2.2));
    light += pow(max(p.sparkle, vec3<f32>(0.0)), vec3<f32>(2.2)) * 2.5 * card.strength;
    light += vec3<f32>(p.glint) * 0.35 * card.strength;
    return vec4<f32>(light, p.alpha);
}
