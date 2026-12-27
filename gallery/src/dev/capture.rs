//! Headless-style screenshots for checking the look without a mouse.
//!
//! Inactive unless `HOLO_CAPTURE` is set:
//!
//! ```sh
//! HOLO_CAPTURE=shot.png HOLO_POINTER=0,0.8,0.2 cargo run -p gallery
//! ```
//!
//! - `HOLO_CAPTURE`: PNG to write, after which the app exits.
//! - `HOLO_POINTER=i,u,v`: pretend the pointer is over card `i` at UV `(u, v)`.
//! - `HOLO_FOCUS=i`: inspect card `i`.
//! - `HOLO_FLIP=i`: flip card `i`.

use std::f32::consts::PI;

use bevy::{
    camera::RenderTarget,
    prelude::*,
    render::{
        render_resource::TextureFormat,
        view::screenshot::{Screenshot, save_to_disk},
    },
};

use crate::{AppSystems, card::Card, input::CardFocus};

/// Seconds to wait (pipelines compiling, springs settling) before the screenshot.
const SETTLE_SECS: f32 = 6.0;

pub struct CapturePlugin;

impl Plugin for CapturePlugin {
    fn build(&self, app: &mut App) {
        let Ok(path) = std::env::var("HOLO_CAPTURE") else {
            return;
        };
        let pointer = std::env::var("HOLO_POINTER").ok().and_then(|s| {
            let parts: Vec<f32> = s.split(',').filter_map(|p| p.trim().parse().ok()).collect();
            (parts.len() == 3).then(|| (parts[0] as usize, Vec2::new(parts[1], parts[2])))
        });
        let index = |name| std::env::var(name).ok().and_then(|s| s.parse().ok());
        app.insert_resource(Capture {
            path,
            pointer,
            focus: index("HOLO_FOCUS"),
            flip: index("HOLO_FLIP"),
            frame: 0,
            shot_frame: None,
            target: None,
        })
        .add_systems(PostStartup, render_offscreen)
        .add_systems(
            Update,
            drive_capture
                .after(AppSystems::Pick)
                .before(AppSystems::Interact),
        );
    }
}

#[derive(Resource)]
struct Capture {
    path: String,
    pointer: Option<(usize, Vec2)>,
    focus: Option<usize>,
    flip: Option<usize>,
    frame: u32,
    shot_frame: Option<u32>,
    target: Option<Handle<Image>>,
}

/// Renders into an image instead of the window, so capturing works even when
/// the window isn't visible (minimised, other space, locked screen).
fn render_offscreen(
    mut commands: Commands,
    mut capture: ResMut<Capture>,
    mut images: ResMut<Assets<Image>>,
    camera: Single<Entity, With<Camera3d>>,
) {
    let image = Image::new_target_texture(
        1600,
        900,
        TextureFormat::Rgba8Unorm,
        Some(TextureFormat::Rgba8UnormSrgb),
    );
    let handle = images.add(image);
    commands
        .entity(*camera)
        .insert(RenderTarget::Image(handle.clone().into()));
    capture.target = Some(handle);
}

fn drive_capture(
    mut commands: Commands,
    time: Res<Time>,
    mut capture: ResMut<Capture>,
    mut focus: ResMut<CardFocus>,
    mut cards: Query<(Entity, &mut Card)>,
    mut exit: MessageWriter<AppExit>,
) {
    capture.frame += 1;
    let find = |i: usize, cards: &Query<(Entity, &mut Card)>| {
        cards.iter().find(|(_, c)| c.index == i).map(|(e, _)| e)
    };

    if let Some((i, uv)) = capture.pointer {
        focus.hovered = find(i, &cards).map(|e| (e, uv));
    }
    if capture.frame == 1 {
        focus.focused = capture.focus.and_then(|i| find(i, &cards));
        if let Some(i) = capture.flip {
            for (_, mut card) in &mut cards {
                if card.index == i {
                    card.turn_home = PI;
                }
            }
        }
    }

    if capture.shot_frame.is_none() && time.elapsed_secs() > SETTLE_SECS {
        capture.shot_frame = Some(capture.frame);
        commands
            .spawn(Screenshot::image(
                capture.target.clone().expect("render target"),
            ))
            .observe(save_to_disk(capture.path.clone()));
    }
    if capture.shot_frame.is_some_and(|f| capture.frame == f + 20) {
        exit.write(AppExit::Success);
    }
}
