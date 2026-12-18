//! The camera and its post-processing.

use std::f32::consts::PI;

use bevy::{core_pipeline::tonemapping::Tonemapping, post_process::bloom::Bloom, prelude::*};

use crate::{AppSystems, input::PointerInput, layout::Layout};

/// The camera's vertical field of view.
pub const FOV: f32 = PI / 4.0;

/// Below this many logical pixels on its shorter side, a viewport counts as a phone's.
const PHONE_SIZE: f32 = 600.0;

pub struct CameraPlugin;

impl Plugin for CameraPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(ClearColor(Color::srgb(0.03, 0.03, 0.05)))
            .add_systems(Startup, spawn_camera)
            .add_systems(Update, drop_bloom_on_phones.in_set(AppSystems::Present));
    }
}

fn spawn_camera(mut commands: Commands) {
    commands.spawn((
        Camera3d::default(),
        Projection::Perspective(PerspectiveProjection {
            fov: FOV,
            ..default()
        }),
        // The layout moves it back or forth to fit the viewport.
        Transform::from_xyz(0.0, 0.0, 12.0),
        // Linear tonemapping keeps the colours as designed; values above 1 (glare,
        // glitter) still feed the bloom.
        Tonemapping::Linear,
        // The card shader smooths its own edges, so MSAA would only add cost.
        Msaa::Off,
        Bloom {
            intensity: 0.12,
            ..Bloom::NATURAL
        },
    ));
}

/// Bloom costs a millisecond or more a frame however small the screen, which a
/// phone feels. On a touch screen or a small viewport, do without it.
fn drop_bloom_on_phones(
    mut commands: Commands,
    layout: Res<Layout>,
    pointer: Res<PointerInput>,
    camera: Single<Entity, (With<Camera3d>, With<Bloom>)>,
) {
    let small = layout.size != Vec2::ZERO && layout.size.min_element() < PHONE_SIZE;
    if pointer.touch || small {
        commands.entity(*camera).remove::<Bloom>();
    }
}
