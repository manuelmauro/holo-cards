//! Holographic trading cards in Bevy.
//!
//! A proof of concept inspired by simeydotme's `pokemon-cards-css`: the CSS
//! layers (holo gradients, glitter, glare and colour-dodge blending) are
//! re-created in one fragment shader. The card is a real 3D object, so the foil
//! reacts to the actual viewing angle as well as to the pointer.
//!
//! Each module is a plugin for one part of the app:
//!
//! - [`card`]: the cards, their foils and shader material, and how they move.
//! - [`layout`]: where the cards and the camera go for the viewport's shape.
//! - [`input`]: mouse and touch, picking, and the gestures that move cards.
//! - [`camera`]: the camera and its post-processing.
//! - [`ui`]: the on-screen text.
//! - [`dev`]: benchmark and screenshot modes, off unless asked for.
//!
//! Every frame runs through the stages of [`AppSystems`] in order.

mod camera;
mod card;
mod dev;
mod input;
mod layout;
mod ui;

use bevy::{asset::AssetMetaCheck, prelude::*, window::WindowResolution};

/// The stages of a frame, in the order they run.
#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum AppSystems {
    /// Fit the cards and camera to the viewport.
    Layout,
    /// Turn mouse and touch into one pointer.
    ReadInput,
    /// Find the card under the pointer.
    Pick,
    /// Act on clicks, taps, keys and drags.
    Interact,
    /// Move the cards toward their targets.
    Animate,
    /// Pass the result on to the shader, the text and the camera.
    Present,
}

fn main() {
    let default_plugins = DefaultPlugins
        .set(WindowPlugin {
            primary_window: Some(Window {
                title: "Holo Cards".into(),
                resolution: WindowResolution::new(1600, 900),
                // On the web, draw into the page's canvas and follow its size.
                canvas: Some("#bevy".into()),
                fit_canvas_to_parent: true,
                prevent_default_event_handling: true,
                ..default()
            }),
            ..default()
        })
        // A static host has no `.meta` files: don't request them.
        .set(AssetPlugin {
            meta_check: AssetMetaCheck::Never,
            ..default()
        });

    App::new()
        .add_plugins((
            dev::adjust_default_plugins(default_plugins),
            camera::CameraPlugin,
            card::CardPlugin,
            layout::LayoutPlugin,
            input::InputPlugin,
            ui::UiPlugin,
            dev::DevPlugin,
        ))
        .configure_sets(
            Update,
            (
                AppSystems::Layout,
                AppSystems::ReadInput,
                AppSystems::Pick,
                AppSystems::Interact,
                AppSystems::Animate,
                AppSystems::Present,
            )
                .chain(),
        )
        .run();
}
