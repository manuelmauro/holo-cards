//! What clicks, taps, keys and drags do to the cards.

use std::f32::consts::{PI, TAU};

use bevy::prelude::*;

use super::{CardFocus, PointerInput};
use crate::card::{CARD_W, Card};

/// How far a grabbed card tilts at most when dragged up or down (radians).
const MAX_GRAB_TILT: f32 = 0.7;
/// How far ahead a flick carries a released card's turn (seconds of its speed).
const FLICK_TIME: f32 = 0.15;

/// A card held by a finger. It turns with the finger as if picked up: a drag
/// across half its width turns it a quarter, and a drag up or down tilts it.
pub struct Grab {
    pub entity: Entity,
    /// The card's resting turn when it was grabbed.
    turn_home: f32,
    /// Radians of turn per logical pixel of drag, from the card's size on screen.
    radians_per_px: f32,
    /// How far the finger has moved since it touched down.
    drag: Vec2,
    /// The finger's horizontal speed, in pixels per second.
    speed: f32,
}

impl Grab {
    /// The card's turn around its vertical axis.
    pub fn turn(&self) -> f32 {
        self.turn_home + self.drag.x * self.radians_per_px
    }

    /// The card's tilt around the horizontal axis.
    pub fn tilt(&self) -> f32 {
        // Grows with the drag and eases into the limit rather than stopping dead.
        MAX_GRAB_TILT * (self.drag.y * self.radians_per_px / MAX_GRAB_TILT).tanh()
    }

    /// The turn the card settles at once let go: whichever side, front or back,
    /// the turn plus the flick's carry is nearest.
    fn settle(&self) -> f32 {
        let flick = self.speed * self.radians_per_px * FLICK_TIME;
        ((self.turn() + flick) / PI).round() * PI
    }
}

pub fn handle_gestures(
    time: Res<Time>,
    pointer: Res<PointerInput>,
    mouse: Res<ButtonInput<MouseButton>>,
    keys: Res<ButtonInput<KeyCode>>,
    camera: Single<(&Camera, &GlobalTransform)>,
    mut focus: ResMut<CardFocus>,
    mut cards: Query<&mut Card>,
) {
    let hovered = focus.hovered.map(|(entity, _)| entity);
    update_grab(&time, &pointer, *camera, &mut focus, &mut cards);

    // A click or tap inspects a card; another anywhere puts it back.
    if pointer.pressed {
        match (focus.focused, hovered) {
            (None, Some(entity)) => {
                focus.focused = Some(entity);
                // A full turn that the spring unwinds on the way to the centre.
                if let Ok(mut card) = cards.get_mut(entity) {
                    card.turn.value -= TAU;
                }
            }
            (Some(_), _) => focus.focused = None,
            (None, None) => {}
        }
    }
    if keys.just_pressed(KeyCode::Escape) {
        focus.focused = None;
    }
    if (mouse.just_pressed(MouseButton::Right) || keys.just_pressed(KeyCode::KeyF))
        && let Some(entity) = hovered.or(focus.focused)
        && let Ok(mut card) = cards.get_mut(entity)
    {
        card.turn_home += PI;
    }
}

/// Grabs the card a finger touches down on, follows the drag, and lets the
/// card settle on a side when the finger lifts.
fn update_grab(
    time: &Time,
    pointer: &PointerInput,
    (camera, camera_transform): (&Camera, &GlobalTransform),
    focus: &mut CardFocus,
    cards: &mut Query<&mut Card>,
) {
    if pointer.touch_began
        && let Some((entity, _)) = focus.hovered
        && let Ok(card) = cards.get(entity)
    {
        // The card's half-width on screen sets the scale: dragging that far
        // turns it a quarter, as if the finger were holding its edge.
        let center = card.pos.value;
        let edge = center + Vec3::X * CARD_W / 2.0;
        let half_width_px = camera
            .world_to_viewport(camera_transform, center)
            .ok()
            .zip(camera.world_to_viewport(camera_transform, edge).ok())
            .map_or(100.0, |(a, b)| a.distance(b).max(20.0));
        focus.grab = Some(Grab {
            entity,
            turn_home: card.turn_home,
            radians_per_px: (PI / 2.0) / half_width_px,
            drag: Vec2::ZERO,
            speed: 0.0,
        });
    }

    let Some(grab) = focus.grab.as_mut() else {
        return;
    };
    if let (Some(position), Some(start)) = (pointer.position, pointer.touch_start) {
        let drag = position - start;
        let dt = time.delta_secs().max(1e-3);
        let speed = (drag.x - grab.drag.x) / dt;
        // Smoothed, so one uneven frame doesn't decide the flick.
        grab.speed += (speed - grab.speed) * 0.5;
        grab.drag = drag;
    }
    if (pointer.touch_ended || pointer.touch_start.is_none())
        && let Some(grab) = focus.grab.take()
        && let Ok(mut card) = cards.get_mut(grab.entity)
    {
        card.turn_home = grab.settle();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A grab of a card 100 px wide on screen, dragged by `drag` at `speed`.
    fn grab(turn_home: f32, drag: Vec2, speed: f32) -> Grab {
        Grab {
            entity: Entity::PLACEHOLDER,
            turn_home,
            radians_per_px: (PI / 2.0) / 50.0,
            drag,
            speed,
        }
    }

    #[test]
    fn half_the_card_width_is_a_quarter_turn() {
        let g = grab(0.0, Vec2::new(50.0, 0.0), 0.0);
        assert!((g.turn() - PI / 2.0).abs() < 1e-5);
    }

    #[test]
    fn a_short_drag_settles_back() {
        assert_eq!(grab(0.0, Vec2::new(30.0, 0.0), 0.0).settle(), 0.0);
        assert_eq!(grab(PI, Vec2::new(-30.0, 0.0), 0.0).settle(), PI);
    }

    #[test]
    fn past_a_quarter_turn_the_card_flips() {
        assert_eq!(grab(0.0, Vec2::new(60.0, 0.0), 0.0).settle(), PI);
        assert_eq!(grab(0.0, Vec2::new(-60.0, 0.0), 0.0).settle(), -PI);
    }

    #[test]
    fn a_flick_carries_the_card_over() {
        // Not far enough to flip on its own, but moving fast.
        assert_eq!(grab(0.0, Vec2::new(30.0, 0.0), 400.0).settle(), PI);
        // A flick back the other way cancels a drag that had gone past.
        assert_eq!(grab(0.0, Vec2::new(60.0, 0.0), -400.0).settle(), 0.0);
    }

    #[test]
    fn tilt_eases_into_its_limit() {
        let small = grab(0.0, Vec2::new(0.0, 5.0), 0.0).tilt();
        let huge = grab(0.0, Vec2::new(0.0, 5000.0), 0.0).tilt();
        assert!(small > 0.0 && small < MAX_GRAB_TILT);
        assert!(huge <= MAX_GRAB_TILT && huge > MAX_GRAB_TILT * 0.99);
        assert!(grab(0.0, Vec2::new(0.0, -5000.0), 0.0).tilt() < 0.0);
    }
}
