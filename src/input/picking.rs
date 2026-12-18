//! Which card is under the pointer.

use bevy::prelude::*;

use super::{CardFocus, PointerInput};
use crate::card::{CARD_H, CARD_W, Card};

/// Casts the pointer's ray against each card's resting plane (not the tilted
/// one, which would make the tilt feed back into the pointer and jitter).
pub fn pick_card(
    pointer: Res<PointerInput>,
    camera: Single<(&Camera, &GlobalTransform)>,
    cards: Query<(Entity, &Card)>,
    mut focus: ResMut<CardFocus>,
) {
    let (camera, camera_transform) = *camera;
    let ray = pointer
        .position
        .and_then(|position| camera.viewport_to_world(camera_transform, position).ok());

    let mut nearest: Option<(f32, Entity, Vec2)> = None;
    if let Some(ray) = ray {
        for (entity, card) in &cards {
            // While a card is inspected or held, only it reacts.
            if focus.focused.is_some_and(|f| f != entity)
                || focus.grab.as_ref().is_some_and(|g| g.entity != entity)
            {
                continue;
            }
            let center = card.pos.value;
            let Some(t) = ray.intersect_plane(center, InfinitePlane3d::new(Vec3::Z)) else {
                continue;
            };
            let uv = card_uv(ray.get_point(t) - center);
            let inside = uv.cmpge(Vec2::ZERO).all() && uv.cmple(Vec2::ONE).all();
            if inside && nearest.is_none_or(|(nearest_t, ..)| t < nearest_t) {
                nearest = Some((t, entity, uv));
            }
        }
    }
    focus.hovered = nearest.map(|(_, entity, uv)| (entity, uv));
}

/// A point relative to a card's centre, in the card's UV space (0..1, y down).
fn card_uv(local: Vec3) -> Vec2 {
    Vec2::new(local.x / CARD_W + 0.5, 0.5 - local.y / CARD_H)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn corners_map_to_uv_corners() {
        let top_left = Vec3::new(-CARD_W / 2.0, CARD_H / 2.0, 0.0);
        assert_eq!(card_uv(top_left), Vec2::ZERO);
        assert_eq!(card_uv(-top_left), Vec2::ONE);
        assert_eq!(card_uv(Vec3::ZERO), Vec2::splat(0.5));
    }
}
