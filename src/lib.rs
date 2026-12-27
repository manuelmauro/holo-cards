//! Holographic cards for Bevy games, after `pokemon-cards-css`: a card you
//! draw yourself, with printed text and a foil over it that answers to the
//! way the card is turned.
//!
//! The crate has the parts, and a game puts them together:
//!
//! - **The face is the game's.** A component that implements [`Face`] names
//!   a WESL shader that draws the art and the frame, says how the card
//!   looks now ([`Look`]), and sends the shader data of its own.
//! - **The layout is the game's.** A `const` list of [`Area`]s is the
//!   layout: the text is printed in them, and the shader finds the same
//!   ones in `card.regions`.
//! - **The foil is a choice.** A [`Foil`] is a [`Pattern`], how far it
//!   [reaches](Reach), how much of it shows, and how fine it is. A shader
//!   can lay another over it, or its own instead.
//!
//! A card is a node of the UI ([`UiCardPlugin`], spawned with
//! [`ui_card`]), or, with the feature `mesh`, a rectangle in a 3D scene
//! (`MeshCardPlugin`). In the UI it turns under the pointer by its
//! [`Motion`] and comes to rest, after which it asks for no more frames.
//!
//! # The shader
//!
//! ```wgsl
//! import bevy_ui_render::ui_vertex_output::UiVertexOutput;
//! import holo_cards::{
//!     foil,
//!     shape::{fill, sd_round_box},
//!     ui_card::{begin, card, finish},
//! };
//!
//! @fragment
//! fn fragment(in: UiVertexOutput) -> @location(0) vec4<f32> {
//!     var p = begin(in);
//!     let art = card.regions[0];
//!     p.art = fill(sd_round_box(p.q - art.xy, art.zw, 4.0), p.aa);
//!     p.color = mix(card.hue.rgb * 0.3, card.hue.rgb, p.art);
//!     p.color = mix(p.color, vec3<f32>(1.0), p.text);
//!     p.ink = p.text;
//!     return finish(in, foil::apply(card, p));
//! }
//! ```
//!
//! The modules are `noise`, `blend`, `shape`, `surface`, `foil`, `edge`,
//! `ui_card` and `mesh_card`. Colours are worked out in sRGB. Foils dodge
//! and overlay what is printed, which leaves pure black and white as they
//! are: keep the art in the middle tones.

mod foil;
mod look;
mod material;
mod mipmap;
mod motion;
mod print;
mod spring;

use bevy::{prelude::*, shader::load_shader_library};

pub use foil::{Foil, Pattern, Reach};
pub use look::{Area, Edge, Face, Look, MAX_REGIONS};
pub use material::{CardMaterial, UiCardPlugin, ui_card};
#[cfg(feature = "mesh")]
pub use material::{Light, MeshCardPlugin};
pub use motion::{CardSystems, Motion};
pub use print::{Atlas, Line, Sheet, SheetId};
pub use spring::Spring;

/// The shaders and the text's atlas. [`UiCardPlugin`] and `MeshCardPlugin`
/// add it.
pub struct HoloCardsPlugin;

impl Plugin for HoloCardsPlugin {
    fn build(&self, app: &mut App) {
        load_shader_library!(app, "noise.wesl");
        load_shader_library!(app, "blend.wesl");
        load_shader_library!(app, "shape.wesl");
        load_shader_library!(app, "surface.wesl");
        load_shader_library!(app, "foil.wesl");
        load_shader_library!(app, "edge.wesl");
        load_shader_library!(app, "ui_card.wesl");
        #[cfg(feature = "mesh")]
        load_shader_library!(app, "mesh_card.wesl");
        app.add_plugins(print::PrintPlugin);
    }
}
