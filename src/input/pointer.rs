//! Mouse and touch, turned into one pointer.

use bevy::{prelude::*, window::PrimaryWindow};

/// A touch that moves less than this (logical pixels) before lifting is a tap.
const TAP_SLOP: f32 = 12.0;

/// What the pointer did this frame, mouse or touch alike.
#[derive(Resource, Default)]
pub struct PointerInput {
    pub position: Option<Vec2>,
    /// Left click, or a tap.
    pub pressed: bool,
    /// The last input came from a touch screen.
    pub touch: bool,
    /// A finger touched down this frame, at `position`.
    pub touch_began: bool,
    /// Where the held finger touched down.
    pub touch_start: Option<Vec2>,
    /// A finger lifted this frame (as a tap or not).
    pub touch_ended: bool,
}

/// A short touch that barely moved counts as a click; a longer one is a drag
/// (see the gestures).
pub fn read_pointer(
    window: Single<&Window, With<PrimaryWindow>>,
    mouse: Res<ButtonInput<MouseButton>>,
    touches: Res<Touches>,
    mut pointer: ResMut<PointerInput>,
) {
    let held = touches.iter().next();
    let released = touches.iter_just_released().next();
    let tap = touches
        .iter_just_released()
        .find(|touch| touch.distance().length() < TAP_SLOP);

    pointer.touch_began = touches.iter_just_pressed().next().is_some();
    pointer.touch_start = held.map(|touch| touch.start_position());
    pointer.touch_ended = released.is_some();
    if held.is_some() || released.is_some() {
        pointer.touch = true;
        pointer.position = held.or(tap).or(released).map(|touch| touch.position());
        pointer.pressed = tap.is_some();
        return;
    }

    // Browsers may also report a touch as mouse input; while the last input
    // was a touch, a mouse only counts once it moves.
    let cursor = window.cursor_position();
    if pointer.touch && (cursor.is_none() || cursor == pointer.position) {
        pointer.position = None;
        pointer.pressed = false;
        return;
    }
    pointer.touch = false;
    pointer.position = cursor;
    pointer.pressed = mouse.just_pressed(MouseButton::Left);
}
