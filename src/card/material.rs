//! The card's shader material: one per face, kept in step with the card's
//! pose and the pointer every frame.

use bevy::{
    prelude::*,
    reflect::TypePath,
    render::render_resource::{AsBindGroup, ShaderType},
    shader::ShaderRef,
};

use super::{Card, Foil};
use crate::dev;

const SHADER_PATH: &str = "shaders/holo_card.wesl";

/// Shader id of the card back; must match `BACK` in `holo_card.wesl`.
const BACK_ID: u32 = 100;

/// Data sent to `holo_card.wesl`; must match `CardUniform` there.
#[derive(ShaderType, Clone, Copy, Debug, Default)]
struct CardUniform {
    frame_color: Vec4,
    sky_color: Vec4,
    ground_color: Vec4,
    /// The card's right and up axes in world space (w unused).
    card_right: Vec4,
    card_up: Vec4,
    /// Pointer position on the card in UV space (0..1, y down).
    pointer: Vec2,
    /// 0 when the pointer is away, 1 when it is over the card.
    hover: f32,
    seed: f32,
    variant: u32,
    /// Darkens cards pushed into the background while another is inspected.
    dim: f32,
    /// Where this card's text is in the text atlas: UV offset, then size.
    text_cell: Vec4,
}

#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub struct CardMaterial {
    #[uniform(0)]
    uniform: CardUniform,
    /// The printed text of all the cards; see `text.rs`.
    #[texture(1)]
    #[sampler(2)]
    pub(super) text: Handle<Image>,
}

impl CardMaterial {
    /// The front and back of a card with this foil. `seed` varies the art
    /// between cards; `text_cell` says where its text is in `text`.
    pub fn faces(
        foil: Foil,
        seed: f32,
        text: &Handle<Image>,
        text_cell: Vec4,
    ) -> [CardMaterial; 2] {
        let [frame, sky, ground] = foil.palette();
        let front = CardUniform {
            frame_color: frame.to_srgba().to_vec4(),
            sky_color: sky.to_srgba().to_vec4(),
            ground_color: ground.to_srgba().to_vec4(),
            seed,
            variant: foil.shader_id(),
            text_cell,
            ..default()
        };
        let back = CardUniform {
            variant: BACK_ID,
            ..front
        };
        [front, back].map(|uniform| CardMaterial {
            uniform,
            text: text.clone(),
        })
    }
}

impl Material for CardMaterial {
    fn fragment_shader() -> ShaderRef {
        SHADER_PATH.into()
    }

    // Blended so the rounded corners are smooth.
    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Blend
    }
}

/// The materials of a card's two faces.
#[derive(Component)]
pub struct CardFaces {
    pub front: Handle<CardMaterial>,
    pub back: Handle<CardMaterial>,
}

/// Copies each card's pose and pointer state into its materials.
pub fn sync_materials(
    cards: Query<(&Card, &CardFaces, &Transform)>,
    mut materials: ResMut<Assets<CardMaterial>>,
) {
    if dev::bench::off("materials") {
        return;
    }
    for (card, faces, transform) in &cards {
        let right = transform.rotation * Vec3::X;
        let up = transform.rotation * Vec3::Y;
        // The back is turned around, so its right is the front's left.
        for (handle, side_right) in [(&faces.front, right), (&faces.back, -right)] {
            if let Some(mut material) = materials.get_mut(handle) {
                let u = &mut material.uniform;
                u.card_right = side_right.extend(0.0);
                u.card_up = up.extend(0.0);
                u.pointer = card.pointer.value;
                u.hover = card.hover;
                u.dim = card.dim;
            }
        }
    }
}
