//! Development tools, off unless their environment variable is set:
//! `HOLO_BENCH` for the frame-time benchmark, `HOLO_CAPTURE` for screenshots.

pub mod bench;
mod capture;

use bevy::prelude::*;

pub use bench::adjust_default_plugins;

pub struct DevPlugin;

impl Plugin for DevPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((bench::BenchPlugin, capture::CapturePlugin));
    }
}
