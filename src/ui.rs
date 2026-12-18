//! The on-screen text: the name of the card in focus, and a hint at the
//! controls that matches the input in use.

use bevy::prelude::*;

use crate::{
    AppSystems,
    card::Card,
    input::{CardFocus, PointerInput},
};

const MOUSE_HINT: &str =
    "Hover to tilt  |  Click to inspect  |  Right-click or F to flip  |  Esc to put back";
const TOUCH_HINT: &str =
    "Drag a card to turn it over  |  Tap to inspect  |  Tap again to put it back";

pub struct UiPlugin;

impl Plugin for UiPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_text).add_systems(
            Update,
            (update_label, update_hint).in_set(AppSystems::Present),
        );
    }
}

#[derive(Component)]
struct CardLabel;

#[derive(Component)]
struct HintText;

fn spawn_text(mut commands: Commands) {
    commands.spawn((
        HintText,
        Text::new(MOUSE_HINT),
        TextFont {
            font_size: FontSize::Px(16.0),
            ..default()
        },
        TextColor(Color::srgba(1.0, 1.0, 1.0, 0.55)),
        Node {
            position_type: PositionType::Absolute,
            bottom: px(18),
            left: px(24),
            right: px(24),
            ..default()
        },
    ));
    commands.spawn((
        CardLabel,
        Text::new(""),
        TextFont {
            font_size: FontSize::Px(26.0),
            ..default()
        },
        TextColor(Color::srgba(1.0, 1.0, 1.0, 0.9)),
        Node {
            position_type: PositionType::Absolute,
            top: px(18),
            left: px(24),
            ..default()
        },
    ));
}

fn update_label(
    focus: Res<CardFocus>,
    cards: Query<&Card>,
    mut label: Single<&mut Text, With<CardLabel>>,
) {
    let entity = focus.focused.or(focus.hovered.map(|(entity, _)| entity));
    let name = entity
        .and_then(|entity| cards.get(entity).ok())
        .map_or("", |card| card.foil.name());
    set_text(&mut label, name);
}

fn update_hint(pointer: Res<PointerInput>, mut hint: Single<&mut Text, With<HintText>>) {
    let text = if pointer.touch {
        TOUCH_HINT
    } else {
        MOUSE_HINT
    };
    set_text(&mut hint, text);
}

/// Sets the text only when it differs, so the UI isn't re-laid out every frame.
fn set_text(text: &mut Text, value: &str) {
    if text.0 != value {
        text.0 = value.to_string();
    }
}
