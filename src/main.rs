//! Holographic trading cards in Bevy.
//!
//! A proof of concept inspired by simeydotme's `pokemon-cards-css`: the CSS
//! layers (holo gradients, glitter, glare and colour-dodge blending) are
//! re-created in one fragment shader. The card is a real 3D object, so the foil
//! reacts to the actual viewing angle as well as to the pointer.
//!
//! Controls: hover to tilt, left-click to inspect a card (click again or Esc
//! to put it back), right-click or `F` to flip.

mod bench;
mod capture;

use std::f32::consts::{PI, TAU};
use std::ops::{Add, Mul, Sub};

use bevy::{
    asset::AssetMetaCheck,
    core_pipeline::tonemapping::Tonemapping,
    post_process::bloom::Bloom,
    prelude::*,
    reflect::TypePath,
    render::render_resource::{AsBindGroup, ShaderType},
    shader::ShaderRef,
    window::{PrimaryWindow, WindowResolution},
};

const SHADER_PATH: &str = "shaders/holo_card.wesl";

/// Card size in world units (standard 63 × 88 mm ratio).
const CARD_W: f32 = 2.5;
const CARD_H: f32 = 3.5;

/// Maximum tilt (radians) around the Y and X axes when the pointer is at an edge.
const MAX_TILT: Vec2 = Vec2::new(0.38, 0.32);
/// Distance between card centres in the grid.
const GRID_STEP: Vec2 = Vec2::new(3.1, 4.0);
/// The camera's vertical field of view.
const FOV: f32 = PI / 4.0;
/// Room around the grid, as a factor of its half-size.
const GRID_MARGIN: f32 = 1.3;
/// How much of the screen an inspected card fills, along its tighter axis.
const FOCUS_FILL: f32 = 0.62;
/// A touch that moves less than this (logical pixels) before lifting is a tap.
const TAP_SLOP: f32 = 12.0;
/// How far a grabbed card tilts at most when dragged up or down (radians).
const MAX_GRAB_TILT: f32 = 0.7;
/// How far ahead a flick carries a released card's turn (seconds of its speed).
const FLICK_TIME: f32 = 0.15;

/// The foil treatments, after the ones in `pokemon-cards-css`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Foil {
    RegularHolo,
    ReverseHolo,
    Cosmos,
    RainbowRare,
    SecretGold,
    Radiant,
}

impl Foil {
    const ALL: [Foil; 6] = [
        Foil::RegularHolo,
        Foil::ReverseHolo,
        Foil::Cosmos,
        Foil::RainbowRare,
        Foil::SecretGold,
        Foil::Radiant,
    ];

    fn name(self) -> &'static str {
        match self {
            Foil::RegularHolo => "Regular Holo",
            Foil::ReverseHolo => "Reverse Holo",
            Foil::Cosmos => "Cosmos Holo",
            Foil::RainbowRare => "Rainbow Rare",
            Foil::SecretGold => "Secret Gold",
            Foil::Radiant => "Radiant",
        }
    }

    fn shader_id(self) -> u32 {
        self as u32
    }

    /// Frame colour, sky colour and ground colour of the card, in sRGB.
    fn palette(self) -> [Color; 3] {
        match self {
            Foil::RegularHolo => [
                Color::srgb(0.96, 0.82, 0.30),
                Color::srgb(0.98, 0.62, 0.35),
                Color::srgb(0.55, 0.20, 0.18),
            ],
            Foil::ReverseHolo => [
                Color::srgb(0.80, 0.82, 0.86),
                Color::srgb(0.55, 0.85, 0.70),
                Color::srgb(0.12, 0.38, 0.30),
            ],
            Foil::Cosmos => [
                Color::srgb(0.95, 0.80, 0.30),
                Color::srgb(0.30, 0.25, 0.65),
                Color::srgb(0.08, 0.06, 0.22),
            ],
            Foil::RainbowRare => [
                Color::srgb(0.95, 0.93, 0.97),
                Color::srgb(0.95, 0.70, 0.88),
                Color::srgb(0.45, 0.35, 0.75),
            ],
            Foil::SecretGold => [
                Color::srgb(0.90, 0.72, 0.30),
                Color::srgb(0.98, 0.88, 0.60),
                Color::srgb(0.50, 0.36, 0.12),
            ],
            Foil::Radiant => [
                Color::srgb(0.88, 0.90, 0.95),
                Color::srgb(0.55, 0.75, 0.98),
                Color::srgb(0.15, 0.22, 0.50),
            ],
        }
    }
}

/// Shader id of the card back.
const BACK_ID: u32 = 100;

/// Data sent to `holo_card.wesl`; must match `CardUniform` there.
#[derive(ShaderType, Clone, Copy, Debug, Default)]
struct CardUniform {
    frame_color: Vec4,
    sky_color: Vec4,
    ground_color: Vec4,
    /// The card's right and up axes in world space (w unused).
    card_right: Vec4,
    card_up: Vec4,
    /// Pointer position on the card in UV space (0..1, y down).
    pointer: Vec2,
    /// 0 when the pointer is away, 1 when it is over the card.
    hover: f32,
    seed: f32,
    variant: u32,
    /// Darkens cards pushed into the background while another is inspected.
    dim: f32,
}

#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
struct CardMaterial {
    #[uniform(0)]
    uniform: CardUniform,
}

impl Material for CardMaterial {
    fn fragment_shader() -> ShaderRef {
        SHADER_PATH.into()
    }

    // Blended so the rounded corners are smooth.
    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Blend
    }
}

/// A damped spring, used for every animated value so motion feels physical,
/// like the springs in the CSS original.
#[derive(Clone, Copy, Debug)]
struct Spring<T> {
    value: T,
    velocity: T,
}

impl<T> Spring<T>
where
    T: Copy + Add<Output = T> + Sub<Output = T> + Mul<f32, Output = T>,
{
    fn new(value: T, zero: T) -> Self {
        Self {
            value,
            velocity: zero,
        }
    }

    fn step(&mut self, target: T, stiffness: f32, damping: f32, dt: f32) {
        let accel = (target - self.value) * stiffness - self.velocity * damping;
        self.velocity = self.velocity + accel * dt;
        self.value = self.value + self.velocity * dt;
    }
}

#[derive(Component)]
pub struct Card {
    pub index: usize,
    foil: Foil,
    home: Vec3,
    front: Handle<CardMaterial>,
    back: Handle<CardMaterial>,
    /// The turn the card rests at: a multiple of π, odd when it shows its back.
    pub turn_home: f32,
    pos: Spring<Vec3>,
    tilt: Spring<Vec2>,
    pointer: Spring<Vec2>,
    /// Rotation around Y for flipping and the spin when a card is inspected.
    turn: Spring<f32>,
    hover: f32,
    dim: f32,
}

/// Which card is under the pointer, and which one is being inspected.
#[derive(Resource, Default)]
pub struct CardFocus {
    /// The hovered card and the pointer's UV on it.
    pub hovered: Option<(Entity, Vec2)>,
    pub focused: Option<Entity>,
    /// The card a finger is holding.
    grab: Option<Grab>,
}

/// A card held by a finger. It turns with the finger as if picked up: a drag
/// across half its width turns it a quarter, and a drag up or down tilts it.
struct Grab {
    entity: Entity,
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
    fn turn(&self) -> f32 {
        self.turn_home + self.drag.x * self.radians_per_px
    }

    fn tilt(&self) -> f32 {
        // Grows with the drag and eases into the limit rather than stopping dead.
        MAX_GRAB_TILT * (self.drag.y * self.radians_per_px / MAX_GRAB_TILT).tanh()
    }
}

/// Card positions and camera distance for the current viewport shape.
#[derive(Resource, Default)]
struct Layout {
    size: Vec2,
    focus_pos: Vec3,
}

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

#[derive(Component)]
struct CardLabel;

#[derive(Component)]
struct HintText;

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
            bench::adjust_plugins(default_plugins),
            MaterialPlugin::<CardMaterial>::default(),
            capture::CapturePlugin,
            bench::BenchPlugin,
        ))
        .insert_resource(ClearColor(Color::srgb(0.03, 0.03, 0.05)))
        .init_resource::<CardFocus>()
        .init_resource::<Layout>()
        .init_resource::<PointerInput>()
        .add_systems(Startup, (setup_scene, setup_ui))
        .add_systems(
            Update,
            (
                layout_cards,
                read_pointer,
                pick_card,
                handle_input,
                animate_cards,
                update_materials,
                update_label,
                update_hint,
                drop_bloom_on_phones,
            )
                .chain(),
        )
        .run();
}

fn setup_scene(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<CardMaterial>>,
) {
    commands.spawn((
        Camera3d::default(),
        Projection::Perspective(PerspectiveProjection {
            fov: FOV,
            ..default()
        }),
        // `layout_cards` moves it back or forth to fit the viewport.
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

    let quad = meshes.add(Rectangle::new(CARD_W, CARD_H));

    for (i, foil) in Foil::ALL.into_iter().enumerate() {
        // `layout_cards` sets the real place once the viewport size is known.
        let home = Vec3::ZERO;

        let [frame, sky, ground] = foil.palette();
        let uniform = CardUniform {
            frame_color: frame.to_srgba().to_vec4(),
            sky_color: sky.to_srgba().to_vec4(),
            ground_color: ground.to_srgba().to_vec4(),
            seed: i as f32 * 1.37 + 0.5,
            variant: foil.shader_id(),
            ..default()
        };
        let front = materials.add(CardMaterial { uniform });
        let back = materials.add(CardMaterial {
            uniform: CardUniform {
                variant: BACK_ID,
                ..uniform
            },
        });

        commands
            .spawn((
                Card {
                    index: i,
                    foil,
                    home,
                    front: front.clone(),
                    back: back.clone(),
                    turn_home: 0.0,
                    pos: Spring::new(home, Vec3::ZERO),
                    tilt: Spring::new(Vec2::ZERO, Vec2::ZERO),
                    pointer: Spring::new(Vec2::splat(0.5), Vec2::ZERO),
                    turn: Spring::new(0.0, 0.0),
                    hover: 0.0,
                    dim: 0.0,
                },
                Transform::from_translation(home),
                Visibility::default(),
            ))
            .with_children(|card| {
                card.spawn((Mesh3d(quad.clone()), MeshMaterial3d(front)));
                // The back is the same quad turned around; back-face culling
                // shows exactly one side at a time.
                card.spawn((
                    Mesh3d(quad.clone()),
                    MeshMaterial3d(back),
                    Transform::from_rotation(Quat::from_rotation_y(PI)),
                ));
            });
    }
}

fn setup_ui(mut commands: Commands) {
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

const MOUSE_HINT: &str =
    "Hover to tilt  |  Click to inspect  |  Right-click or F to flip  |  Esc to put back";
const TOUCH_HINT: &str =
    "Drag a card to turn it over  |  Tap to inspect  |  Tap again to put it back";

/// Lays the cards out for the viewport's shape (three columns when wide, two
/// when tall), moves the camera so the grid fits, and picks where an
/// inspected card goes so it fills the screen without being cut off.
/// Runs again whenever the viewport changes size.
fn layout_cards(
    mut layout: ResMut<Layout>,
    camera: Single<(&Camera, &mut Transform)>,
    mut cards: Query<&mut Card>,
) {
    let (camera, mut camera_transform) = camera.into_inner();
    let Some(size) = camera.logical_viewport_size() else {
        return;
    };
    if size == layout.size || size.min_element() < 1.0 {
        return;
    }
    layout.size = size;

    let aspect = size.x / size.y;
    let tan = (FOV / 2.0).tan();
    let cols = if aspect < 1.0 { 2 } else { 3 };
    let rows = Foil::ALL.len().div_ceil(cols);

    let extent = Vec2::new(
        (cols - 1) as f32 * GRID_STEP.x + CARD_W,
        (rows - 1) as f32 * GRID_STEP.y + CARD_H,
    ) / 2.0
        * GRID_MARGIN;
    let distance = (extent.y / tan).max(extent.x / (tan * aspect));
    camera_transform.translation = Vec3::new(0.0, 0.0, distance);

    let focus_distance =
        (CARD_H / 2.0 / (FOCUS_FILL * tan)).max(CARD_W / 2.0 / (FOCUS_FILL * tan * aspect));
    layout.focus_pos = Vec3::new(0.0, 0.0, distance - focus_distance);

    for mut card in &mut cards {
        let (col, row) = (card.index % cols, card.index / cols);
        card.home = Vec3::new(
            (col as f32 - (cols - 1) as f32 / 2.0) * GRID_STEP.x,
            ((rows - 1) as f32 / 2.0 - row as f32) * GRID_STEP.y,
            0.0,
        );
        // Jump rather than fly: on the web the window starts at a default size
        // and is resized to the page a few frames later.
        card.pos.value = card.home;
    }
}

/// Turns mouse and touch into one pointer. A short touch that barely moved is
/// a click; a longer one grabs the card under it (see `update_grab`).
fn read_pointer(
    window: Single<&Window, With<PrimaryWindow>>,
    mouse: Res<ButtonInput<MouseButton>>,
    touches: Res<Touches>,
    mut pointer: ResMut<PointerInput>,
) {
    let held = touches.iter().next();
    let tap = touches
        .iter_just_released()
        .find(|touch| touch.distance().length() < TAP_SLOP);

    let released = touches.iter_just_released().next();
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

/// Casts the cursor ray against each card's resting plane (not the tilted one,
/// which would make the tilt feed back into the pointer and jitter).
pub fn pick_card(
    pointer: Res<PointerInput>,
    camera: Single<(&Camera, &GlobalTransform)>,
    cards: Query<(Entity, &Card)>,
    mut focus: ResMut<CardFocus>,
) {
    let (camera, camera_transform) = *camera;
    let ray = pointer
        .position
        .and_then(|cursor| camera.viewport_to_world(camera_transform, cursor).ok());

    let mut best: Option<(f32, Entity, Vec2)> = None;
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
            let local = ray.get_point(t) - center;
            let uv = Vec2::new(local.x / CARD_W + 0.5, 0.5 - local.y / CARD_H);
            let inside = uv.cmpge(Vec2::ZERO).all() && uv.cmple(Vec2::ONE).all();
            if inside && best.is_none_or(|(best_t, ..)| t < best_t) {
                best = Some((t, entity, uv));
            }
        }
    }
    focus.hovered = best.map(|(_, entity, uv)| (entity, uv));
}

pub fn handle_input(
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

/// Grabs the card a finger touches down on, follows the drag, and on release
/// lets the card settle on whichever side the turn (plus any flick) is nearest.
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
    if pointer.touch_ended || pointer.touch_start.is_none() {
        let grab = focus.grab.take().expect("grab checked above");
        if let Ok(mut card) = cards.get_mut(grab.entity) {
            let flick = grab.speed * grab.radians_per_px * FLICK_TIME;
            card.turn_home = ((grab.turn() + flick) / PI).round() * PI;
        }
    }
}

fn animate_cards(
    time: Res<Time>,
    focus: Res<CardFocus>,
    pointer: Res<PointerInput>,
    layout: Res<Layout>,
    mut cards: Query<(Entity, &mut Card, &mut Transform)>,
) {
    // Clamp so a hitch can't make the springs explode.
    let dt = time.delta_secs().min(1.0 / 30.0);
    let t = time.elapsed_secs();

    for (entity, mut card, mut transform) in &mut cards {
        let grab = focus.grab.as_ref().filter(|grab| grab.entity == entity);
        // A finger only moves the card it holds, not the ones it passes over.
        let hovered_uv = focus
            .hovered
            .filter(|(hovered, _)| *hovered == entity)
            .filter(|_| !pointer.touch || grab.is_some())
            .map(|(_, uv)| uv);
        let is_focused = focus.focused == Some(entity);
        let pushed_back = focus.focused.is_some() && !is_focused;

        let (pointer_target, hover_target) = match hovered_uv {
            Some(uv) => (uv, 1.0),
            None if grab.is_some() => (card.pointer.value, 1.0),
            // An inspected card sways gently on its own so the foil keeps moving.
            None if is_focused => (
                Vec2::new(0.5 + 0.3 * (t * 0.7).sin(), 0.5 + 0.2 * (t * 0.9).cos()),
                0.6,
            ),
            None => (Vec2::splat(0.5), 0.0),
        };
        let tilt_target = match grab {
            // A held card tilts with the finger's vertical drag.
            Some(grab) => Vec2::new(0.0, grab.tilt()),
            // Under a mouse, the card turns its face toward the pointer: that
            // side moves away.
            None => (pointer_target - 0.5) * 2.0 * MAX_TILT,
        };

        let pos_target = if is_focused {
            layout.focus_pos
        } else if pushed_back {
            card.home - Vec3::Z * 1.5
        } else if hovered_uv.is_some() || grab.is_some() {
            card.home + Vec3::Z * 0.35
        } else {
            card.home
        };

        card.pointer.step(pointer_target, 260.0, 26.0, dt);
        card.tilt.step(tilt_target, 140.0, 15.0, dt);
        card.pos.step(pos_target, 70.0, 14.0, dt);
        match grab {
            // Stiff while held, so the card keeps up with the finger.
            Some(grab) => card.turn.step(grab.turn(), 400.0, 40.0, dt),
            None => {
                let home = card.turn_home;
                card.turn.step(home, 45.0, 10.0, dt);
            }
        }
        let ease = 1.0 - (-dt * 8.0).exp();
        card.hover += (hover_target - card.hover) * ease;
        card.dim += (if pushed_back { 1.0 } else { 0.0 } - card.dim) * ease;

        transform.translation = card.pos.value;
        // Tilt is in world space, applied after the flip/spin, so the side
        // under the pointer tilts away whichever face is showing.
        transform.rotation = Quat::from_rotation_y(card.tilt.value.x)
            * Quat::from_rotation_x(card.tilt.value.y)
            * Quat::from_rotation_y(card.turn.value);
    }
}

fn update_materials(
    cards: Query<(&Card, &Transform)>,
    mut materials: ResMut<Assets<CardMaterial>>,
) {
    if bench::off("materials") {
        return;
    }
    for (card, transform) in &cards {
        let right = transform.rotation * Vec3::X;
        let up = transform.rotation * Vec3::Y;
        for (handle, side_right) in [(&card.front, right), (&card.back, -right)] {
            if let Some(mut material) = materials.get_mut(handle) {
                let u = &mut material.uniform;
                u.card_right = side_right.extend(0.0);
                u.card_up = up.extend(0.0);
                u.pointer = card.pointer.value;
                u.hover = card.hover;
                u.dim = card.dim;
            }
        }
    }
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
    if label.0 != name {
        label.0 = name.to_string();
    }
}

fn update_hint(pointer: Res<PointerInput>, mut hint: Single<&mut Text, With<HintText>>) {
    let text = if pointer.touch {
        TOUCH_HINT
    } else {
        MOUSE_HINT
    };
    if hint.0 != text {
        hint.0 = text.to_string();
    }
}

/// Bloom costs a millisecond or more a frame however small the screen, which a
/// phone feels. On a touch screen or a small viewport, do without it.
fn drop_bloom_on_phones(
    mut commands: Commands,
    layout: Res<Layout>,
    pointer: Res<PointerInput>,
    camera: Single<Entity, (With<Camera3d>, With<Bloom>)>,
) {
    let small = layout.size != Vec2::ZERO && layout.size.min_element() < 600.0;
    if pointer.touch || small {
        commands.entity(*camera).remove::<Bloom>();
    }
}
