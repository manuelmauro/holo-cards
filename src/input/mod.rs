//! Mouse and touch: one pointer for both, the card under it, and the gestures
//! that inspect, flip and turn cards.
//!
//! With a mouse, hovering tilts a card toward the pointer, a click inspects it
//! (another puts it back, as does Esc) and right-click or F flips it. With a
//! finger, dragging a card turns it as if picked up, and a tap inspects it.

mod gestures;
mod picking;
mod pointer;

use bevy::prelude::*;

pub use gestures::Grab;
pub use pointer::PointerInput;

use crate::AppSystems;

pub struct InputPlugin;

impl Plugin for InputPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<PointerInput>()
            .init_resource::<CardFocus>()
            .add_systems(
                Update,
                (
                    pointer::read_pointer.in_set(AppSystems::ReadInput),
                    picking::pick_card.in_set(AppSystems::Pick),
                    gestures::handle_gestures.in_set(AppSystems::Interact),
                ),
            );
    }
}

/// Which card is under the pointer, which one is being inspected, and which
/// one a finger is holding.
#[derive(Resource, Default)]
pub struct CardFocus {
    /// The hovered card and the pointer's UV on it.
    pub hovered: Option<(Entity, Vec2)>,
    pub focused: Option<Entity>,
    pub grab: Option<Grab>,
}
