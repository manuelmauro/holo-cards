// The point of a card that a pixel shows, on its way from print to foil.

// Must match `CardUniform` in `material.rs`.
struct CardUniform {
    // The card's own colour, for shaders to tint with.
    hue: vec4<f32>,
    // What the edge is drawn in, and how much of it (alpha).
    edge: vec4<f32>,
    glow: vec4<f32>,
    // The card's axes: x right, y down.
    right: vec4<f32>,
    down: vec4<f32>,
    // This card's cell in the text's page: UV offset, then size.
    text_cell: vec4<f32>,
    // The layout's areas, by their number in Rust: centre, then half-size.
    regions: array<vec4<f32>, 12>,
    // The card's size on screen, in dp, and in the units it is laid out in.
    size: vec2<f32>,
    design: vec2<f32>,
    // Where the light is on the card, from 0 to 1, and how bright.
    pointer: vec2<f32>,
    hover: f32,
    // How far around the card its shadow and glow reach, in dp.
    bleed: f32,
    radius: f32,
    strength: f32,
    // The edge's width, and the length of a dash and its gap; 0 is solid.
    edge_width: f32,
    dash: f32,
    seed: f32,
    // The foil; see `foil.wesl`.
    pattern: u32,
    reach: u32,
    foil: f32,
    density: f32,
    bands: f32,
    gilding: f32,
    shadow: f32,
}

struct Surface {
    // Where on the card, in the units it is laid out in: from its centre,
    // y down. `half` is its half-size in them.
    q: vec2<f32>,
    half: vec2<f32>,
    // The same from 0 to 1 on each axis, and in half-heights.
    uv: vec2<f32>,
    s: vec2<f32>,
    // A pixel, in the units of `q`, for anti-aliasing.
    aa: f32,
    // Which way the card is seen from: 0 is straight on. Move what is drawn
    // by this to give it depth.
    look: vec2<f32>,
    // Seconds; 0 in the UI, where a card at rest isn't drawn again.
    time: f32,
    // The card's coverage, and how much text is printed here.
    alpha: f32,
    text: f32,
    // The distance to the card's outline, below 0 inside it.
    outline: f32,

    // For the game's shader to draw. The colour is sRGB.
    color: vec3<f32>,
    // The illustration, the border, and the text and symbols that foil
    // should not wash out: how much of each is here.
    art: f32,
    frame: f32,
    ink: f32,

    // Light over the colour, brighter than print can be; and a glint that
    // slides over the card as it turns.
    sparkle: vec3<f32>,
    glint: f32,
}
