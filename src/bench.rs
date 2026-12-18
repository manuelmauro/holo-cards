//! Frame-time benchmark.
//!
//! Inactive unless `HOLO_BENCH` is set:
//!
//! ```sh
//! HOLO_BENCH=grid cargo run --release
//! ```
//!
//! - `HOLO_BENCH=idle|grid|focus`: `idle` leaves the cards at rest, `grid`
//!   sweeps a fake pointer over each card in turn, `focus` inspects a card
//!   and sweeps the pointer over it.
//! - `HOLO_BENCH_SIZE=WxH`: render size in pixels (default 3200x1800).
//! - `HOLO_BENCH_SECS`: seconds to measure, after a warm-up (default 10).
//! - `HOLO_BENCH_CARD`: the card `focus` inspects (default 2).
//! - `HOLO_BENCH_OFF=bloom,msaa,materials`: switch parts off to see what they
//!   cost. `materials` stops the per-frame material updates (the foil then no
//!   longer follows the card).
//!
//! On macOS winit paces frames to the display even without vsync, so the
//! benchmark runs without a window or winit, in a loop that starts each frame
//! as soon as the last one ends, and renders into an offscreen image. Each frame
//! waits for the GPU to finish, so frame times include the GPU's work, and the
//! time spent in that wait is reported as `gpu_wait`: how long the GPU was
//! still busy after the CPU had submitted everything.

use std::{
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};

use bevy::{
    app::{PluginGroupBuilder, ScheduleRunnerPlugin},
    camera::RenderTarget,
    prelude::*,
    render::{
        Render, RenderApp, RenderSystems,
        render_resource::{PollType, TextureFormat},
        renderer::RenderDevice,
    },
};

use crate::{Card, CardFocus};

const WARMUP_SECS: f32 = 3.0;

pub struct BenchPlugin;

impl Plugin for BenchPlugin {
    fn build(&self, app: &mut App) {
        let Ok(scene) = std::env::var("HOLO_BENCH") else {
            return;
        };
        let secs = std::env::var("HOLO_BENCH_SECS")
            .ok()
            .and_then(|s| s.parse().ok())
            .unwrap_or(10.0);
        let size = std::env::var("HOLO_BENCH_SIZE")
            .ok()
            .and_then(|s| {
                let (w, h) = s.split_once('x')?;
                Some(UVec2::new(w.parse().ok()?, h.parse().ok()?))
            })
            .unwrap_or(UVec2::new(3200, 1800));
        let gpu_wait = GpuWait::default();
        app.insert_resource(Bench {
            scene,
            secs,
            size,
            started: None,
            last: None,
            frames: Vec::new(),
        })
        .insert_resource(gpu_wait.clone())
        .add_plugins(ScheduleRunnerPlugin::run_loop(Duration::ZERO))
        .add_systems(PostStartup, switch_off)
        .add_systems(PostStartup, render_offscreen)
        .add_systems(
            Update,
            drive_bench
                .after(crate::pick_card)
                .before(crate::handle_input),
        );
        app.sub_app_mut(RenderApp)
            .insert_resource(gpu_wait)
            .add_systems(Render, wait_for_gpu.in_set(RenderSystems::Cleanup));
    }
}

#[derive(Resource)]
struct Bench {
    scene: String,
    secs: f32,
    size: UVec2,
    started: Option<Instant>,
    last: Option<Instant>,
    frames: Vec<Duration>,
}

/// Time the render thread spent waiting for the GPU, per frame.
#[derive(Resource, Clone, Default)]
struct GpuWait(Arc<Mutex<Vec<Duration>>>);

fn wait_for_gpu(device: Res<RenderDevice>, wait: Res<GpuWait>) {
    let start = Instant::now();
    let _ = device.poll(PollType::wait_indefinitely());
    wait.0.lock().unwrap().push(start.elapsed());
}

/// For a benchmark run: no window and no winit.
pub fn adjust_plugins(plugins: PluginGroupBuilder) -> PluginGroupBuilder {
    if std::env::var_os("HOLO_BENCH").is_none() {
        return plugins;
    }
    plugins
        .set(WindowPlugin {
            primary_window: None,
            exit_condition: bevy::window::ExitCondition::DontExit,
            ..default()
        })
        .disable::<bevy::winit::WinitPlugin>()
}

fn render_offscreen(
    mut commands: Commands,
    bench: Res<Bench>,
    mut images: ResMut<Assets<Image>>,
    camera: Single<Entity, With<Camera3d>>,
) {
    let image = Image::new_target_texture(
        bench.size.x,
        bench.size.y,
        TextureFormat::Rgba8Unorm,
        Some(TextureFormat::Rgba8UnormSrgb),
    );
    commands
        .entity(*camera)
        .insert(RenderTarget::Image(images.add(image).into()));
}

/// Whether `HOLO_BENCH_OFF` lists `part`.
pub fn off(part: &str) -> bool {
    std::env::var("HOLO_BENCH_OFF").is_ok_and(|s| s.split(',').any(|p| p.trim() == part))
}

fn switch_off(mut commands: Commands, camera: Single<Entity, With<Camera3d>>) {
    if off("bloom") {
        commands.entity(*camera).remove::<bevy::post_process::bloom::Bloom>();
    }
    if off("msaa") {
        commands.entity(*camera).insert(Msaa::Off);
    }
}

fn stats(label: &str, durations: &[Duration]) -> String {
    let mut ms: Vec<f64> = durations.iter().map(|d| d.as_secs_f64() * 1e3).collect();
    if ms.is_empty() {
        return format!("{label}: none");
    }
    ms.sort_by(f64::total_cmp);
    let pct = |p: f64| ms[((ms.len() - 1) as f64 * p).round() as usize];
    let mean = ms.iter().sum::<f64>() / ms.len() as f64;
    format!(
        "{label}: mean={mean:.3} p50={:.3} p95={:.3} p99={:.3} max={:.3}",
        pct(0.5),
        pct(0.95),
        pct(0.99),
        ms[ms.len() - 1]
    )
}

fn drive_bench(
    time: Res<Time>,
    mut bench: ResMut<Bench>,
    gpu_wait: Res<GpuWait>,
    mut focus: ResMut<CardFocus>,
    cards: Query<(Entity, &Card)>,
    mut exit: MessageWriter<AppExit>,
) {
    let t = time.elapsed_secs();
    let find = |i: usize| cards.iter().find(|(_, c)| c.index == i).map(|(e, _)| e);
    // The pointer circles around the middle of a card.
    let uv = Vec2::new(0.5 + 0.35 * (t * 2.1).cos(), 0.5 + 0.35 * (t * 1.7).sin());

    match bench.scene.as_str() {
        "grid" => {
            let i = (t / 1.5) as usize % cards.iter().len().max(1);
            focus.hovered = find(i).map(|e| (e, uv));
        }
        "focus" => {
            let i = std::env::var("HOLO_BENCH_CARD")
                .ok()
                .and_then(|s| s.parse().ok())
                .unwrap_or(2);
            focus.focused = find(i);
            focus.hovered = find(i).map(|e| (e, uv));
        }
        _ => {}
    }

    if t < WARMUP_SECS {
        gpu_wait.0.lock().unwrap().clear();
        return;
    }
    let now = Instant::now();
    if let Some(last) = bench.last {
        bench.frames.push(now - last);
    }
    bench.last = Some(now);
    let started = *bench.started.get_or_insert(now);
    if (now - started).as_secs_f32() < bench.secs {
        return;
    }

    let mean = bench.frames.iter().sum::<Duration>().as_secs_f64() / bench.frames.len() as f64;
    println!(
        "BENCH scene={} size={}x{} frames={} fps={:.0}\n  {}\n  {}",
        bench.scene,
        bench.size.x,
        bench.size.y,
        bench.frames.len(),
        1.0 / mean,
        stats("frame   ", &bench.frames),
        stats("gpu_wait", &gpu_wait.0.lock().unwrap()),
    );
    exit.write(AppExit::Success);
}
