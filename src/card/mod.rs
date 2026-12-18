//! The cards: what they are, how they are spawned, and how they move.

mod foil;
mod material;
mod spring;
mod text;

use std::f32::consts::PI;

use bevy::prelude::*;

pub use foil::Foil;
use material::{CardFaces, CardMaterial};
use spring::Spring;
use text::TextAtlas;

use crate::{
    AppSystems,
    input::{CardFocus, PointerInput},
    layout::Layout,
};

/// Card size in world units (standard 63 × 88 mm ratio).
pub const CARD_W: f32 = 2.5;
pub const CARD_H: f32 = 3.5;

/// Maximum tilt (radians) around the Y and X axes when the pointer is at an edge.
const MAX_TILT: Vec2 = Vec2::new(0.38, 0.32);

pub struct CardPlugin;

impl Plugin for CardPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((
            MaterialPlugin::<CardMaterial>::default(),
            text::CardTextPlugin,
        ))
        .add_systems(Startup, spawn_cards)
        .add_systems(Update, animate_cards.in_set(AppSystems::Animate))
        .add_systems(Update, material::sync_materials.in_set(AppSystems::Present));
    }
}

#[derive(Component)]
pub struct Card {
    /// The card's place in the grid.
    pub index: usize,
    pub foil: Foil,
    /// Where the card rests in the grid; set by the layout.
    pub home: Vec3,
    /// The turn the card rests at: a multiple of π, odd when it shows its back.
    pub turn_home: f32,
    pub pos: Spring<Vec3>,
    pub tilt: Spring<Vec2>,
    /// Pointer position on the card, in UV space, as the shader sees it.
    pub pointer: Spring<Vec2>,
    /// Rotation around Y for flipping and the spin when a card is inspected.
    pub turn: Spring<f32>,
    /// 0 at rest, 1 under the pointer.
    pub hover: f32,
    /// 0 normally, 1 when pushed back behind an inspected card.
    pub dim: f32,
}

impl Card {
    fn new(index: usize, foil: Foil) -> Self {
        Self {
            index,
            foil,
            home: Vec3::ZERO,
            turn_home: 0.0,
            pos: Spring::new(Vec3::ZERO, Vec3::ZERO),
            tilt: Spring::new(Vec2::ZERO, Vec2::ZERO),
            pointer: Spring::new(Vec2::splat(0.5), Vec2::ZERO),
            turn: Spring::new(0.0, 0.0),
            hover: 0.0,
            dim: 0.0,
        }
    }
}

/// Spawns one card per foil. The layout puts them in place once the viewport
/// size is known.
fn spawn_cards(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<CardMaterial>>,
    text: Res<TextAtlas>,
) {
    let quad = meshes.add(Rectangle::new(CARD_W, CARD_H));

    for (index, foil) in Foil::ALL.into_iter().enumerate() {
        let seed = index as f32 * 1.37 + 0.5;
        let [front, back] = CardMaterial::faces(foil, seed, &text.image, text::atlas_cell(index))
            .map(|m| materials.add(m));

        commands
            .spawn((
                Card::new(index, foil),
                CardFaces {
                    front: front.clone(),
                    back: back.clone(),
                },
                Transform::default(),
                Visibility::default(),
            ))
            .with_children(|card| {
                card.spawn((Mesh3d(quad.clone()), MeshMaterial3d(front)));
                // The back is the same quad turned around; back-face culling
                // shows exactly one side at a time.
                card.spawn((
                    Mesh3d(quad.clone()),
                    MeshMaterial3d(back),
                    Transform::from_rotation(Quat::from_rotation_y(PI)),
                ));
            });
    }
}

/// Moves each card toward where it should be: lifted under the pointer, held
/// by a finger, inspected up close, or pushed back behind an inspected card.
fn animate_cards(
    time: Res<Time>,
    focus: Res<CardFocus>,
    pointer: Res<PointerInput>,
    layout: Res<Layout>,
    mut cards: Query<(Entity, &mut Card, &mut Transform)>,
) {
    // Clamp so a hitch can't make the springs explode.
    let dt = time.delta_secs().min(1.0 / 30.0);
    let t = time.elapsed_secs();

    for (entity, mut card, mut transform) in &mut cards {
        let grab = focus.grab.as_ref().filter(|grab| grab.entity == entity);
        // A finger only moves the card it holds, not the ones it passes over.
        let hovered_uv = focus
            .hovered
            .filter(|(hovered, _)| *hovered == entity)
            .filter(|_| !pointer.touch || grab.is_some())
            .map(|(_, uv)| uv);
        let is_focused = focus.focused == Some(entity);
        let pushed_back = focus.focused.is_some() && !is_focused;

        let (pointer_target, hover_target) = match hovered_uv {
            Some(uv) => (uv, 1.0),
            None if grab.is_some() => (card.pointer.value, 1.0),
            // An inspected card sways gently on its own so the foil keeps moving.
            None if is_focused => (
                Vec2::new(0.5 + 0.3 * (t * 0.7).sin(), 0.5 + 0.2 * (t * 0.9).cos()),
                0.6,
            ),
            None => (Vec2::splat(0.5), 0.0),
        };
        let tilt_target = match grab {
            // A held card tilts with the finger's vertical drag.
            Some(grab) => Vec2::new(0.0, grab.tilt()),
            // Under a mouse, the card turns its face toward the pointer: that
            // side moves away.
            None => (pointer_target - 0.5) * 2.0 * MAX_TILT,
        };

        let pos_target = if is_focused {
            layout.focus_pos
        } else if pushed_back {
            card.home - Vec3::Z * 1.5
        } else if hovered_uv.is_some() || grab.is_some() {
            card.home + Vec3::Z * 0.35
        } else {
            card.home
        };

        card.pointer.step(pointer_target, 260.0, 26.0, dt);
        card.tilt.step(tilt_target, 140.0, 15.0, dt);
        card.pos.step(pos_target, 70.0, 14.0, dt);
        match grab {
            // Stiff while held, so the card keeps up with the finger.
            Some(grab) => card.turn.step(grab.turn(), 400.0, 40.0, dt),
            None => {
                let home = card.turn_home;
                card.turn.step(home, 45.0, 10.0, dt);
            }
        }
        let ease = 1.0 - (-dt * 8.0).exp();
        card.hover += (hover_target - card.hover) * ease;
        card.dim += (if pushed_back { 1.0 } else { 0.0 } - card.dim) * ease;

        transform.translation = card.pos.value;
        // Tilt is in world space, applied after the flip/spin, so the side
        // under the pointer tilts away whichever face is showing.
        transform.rotation = Quat::from_rotation_y(card.tilt.value.x)
            * Quat::from_rotation_x(card.tilt.value.y)
            * Quat::from_rotation_y(card.turn.value);
    }
}
