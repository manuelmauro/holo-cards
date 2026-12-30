//! The cards' material, kept in step with each face and the way it is
//! turned, and the two front ends that draw it.

use std::marker::PhantomData;

use bevy::{
    prelude::*,
    reflect::TypePath,
    render::render_resource::{AsBindGroup, ShaderType},
    shader::ShaderRef,
    window::RequestRedraw,
};

use crate::{
    Atlas, CardSystems, Face, HoloCardsPlugin, Look, MAX_REGIONS, Motion, motion::animate,
};

/// Must match `CardUniform` in `surface.wesl`.
#[derive(ShaderType, Clone, Copy, Debug, Default, PartialEq)]
struct CardUniform {
    hue: Vec4,
    edge: Vec4,
    glow: Vec4,
    right: Vec4,
    down: Vec4,
    text_cell: Vec4,
    regions: [Vec4; MAX_REGIONS],
    size: Vec2,
    design: Vec2,
    pointer: Vec2,
    hover: f32,
    bleed: f32,
    radius: f32,
    strength: f32,
    edge_width: f32,
    dash: f32,
    seed: f32,
    pattern: u32,
    reach: u32,
    foil: f32,
    density: f32,
    bands: f32,
    gilding: f32,
    shadow: f32,
}

/// How a card is turned, and the light on it.
struct Pose {
    right: Vec3,
    down: Vec3,
    pointer: Vec2,
    hover: f32,
}

impl CardUniform {
    fn new(look: &Look, pose: Pose, size: Vec2, text_cell: Vec4) -> Self {
        let srgb = |color: Color| color.to_srgba().to_vec4();
        debug_assert!(
            look.regions.len() <= MAX_REGIONS,
            "a layout has at most {MAX_REGIONS} areas"
        );
        let mut regions = [Vec4::ZERO; MAX_REGIONS];
        for (region, area) in regions.iter_mut().zip(look.regions) {
            *region = area.region();
        }
        Self {
            hue: srgb(look.hue),
            edge: srgb(look.edge.color),
            glow: srgb(look.glow),
            right: pose.right.extend(0.0),
            down: pose.down.extend(0.0),
            text_cell,
            regions,
            size,
            design: look.design.unwrap_or(size),
            pointer: pose.pointer,
            hover: pose.hover,
            bleed: look.bleed,
            radius: look.radius,
            strength: look.strength,
            edge_width: look.edge.width,
            dash: look.edge.dash,
            seed: look.seed,
            pattern: look.foil.pattern as u32,
            reach: look.foil.reach as u32,
            foil: look.foil.amount,
            density: look.foil.density,
            bands: look.foil.bands,
            gilding: look.foil.gilding,
            shadow: look.shadow,
        }
    }
}

/// The material of a card with the face `F`. The crate makes one for each
/// card, and writes to it only when something on the card has changed.
#[derive(Asset, TypePath, AsBindGroup, Clone)]
pub struct CardMaterial<F: Face> {
    #[uniform(0)]
    uniform: CardUniform,
    /// The page the card's text is on; see `print.rs`.
    #[texture(1)]
    #[sampler(2)]
    text: Handle<Image>,
    #[uniform(3)]
    data: F::Data,
}

impl<F: Face> CardMaterial<F> {
    fn new(face: &F, look: &Look, pose: Pose, size: Vec2, atlas: &Atlas) -> Self {
        let (text, cell) = atlas.cell(look.sheet);
        Self {
            uniform: CardUniform::new(look, pose, size, cell),
            text,
            data: face.data(),
        }
    }

    /// Whether `other` would draw anything else.
    fn differs(&self, other: &Self) -> bool {
        self.uniform != other.uniform || self.text != other.text || self.data != other.data
    }
}

/// Adds the material, or writes to it if it has changed. Returns the handle
/// of a new one.
fn keep<F: Face>(
    now: CardMaterial<F>,
    was: Option<&Handle<CardMaterial<F>>>,
    materials: &mut Assets<CardMaterial<F>>,
    redraw: &mut MessageWriter<RequestRedraw>,
) -> Option<Handle<CardMaterial<F>>> {
    let Some(handle) = was else {
        redraw.write(RequestRedraw);
        return Some(materials.add(now));
    };
    let stale = materials.get(handle).is_some_and(|was| was.differs(&now));
    if stale && let Some(mut material) = materials.get_mut(handle) {
        *material = now;
        redraw.write(RequestRedraw);
    }
    None
}

fn add_shared(app: &mut App) {
    if !app.is_plugin_added::<HoloCardsPlugin>() {
        app.add_plugins(HoloCardsPlugin);
    }
}

// ---------------------------------------------------------------------------
// In the UI

impl<F: Face> UiMaterial for CardMaterial<F> {
    fn fragment_shader() -> ShaderRef {
        F::shader()
    }
}

/// Draws the cards with the face `F` that are nodes of the UI: spawn them
/// with [`ui_card`]. Add it once for each kind of face.
pub struct UiCardPlugin<F>(PhantomData<F>);

impl<F> Default for UiCardPlugin<F> {
    fn default() -> Self {
        Self(PhantomData)
    }
}

impl<F: Face> Plugin for UiCardPlugin<F> {
    fn build(&self, app: &mut App) {
        add_shared(app);
        app.add_plugins(UiMaterialPlugin::<CardMaterial<F>>::default())
            .configure_sets(
                PostUpdate,
                (CardSystems::Animate, CardSystems::Sync).chain(),
            )
            .add_systems(
                PostUpdate,
                (
                    animate::<F>.in_set(CardSystems::Animate),
                    sync_ui::<F>.in_set(CardSystems::Sync),
                ),
            );
    }
}

/// A card over the whole of the node it is put in, with its bleed beyond
/// the edges. It takes no part in layout or picking: its parent is the
/// button, the panel or the slot.
pub fn ui_card<F: Face>(face: F, motion: Motion) -> impl Bundle {
    let out = px(-face.look().bleed);
    (
        face,
        motion,
        Node {
            position_type: PositionType::Absolute,
            left: out,
            right: out,
            top: out,
            bottom: out,
            ..default()
        },
        Pickable::IGNORE,
    )
}

type UiCard<F> = (
    Entity,
    &'static F,
    &'static Motion,
    &'static ComputedNode,
    Option<&'static MaterialNode<CardMaterial<F>>>,
);

fn sync_ui<F: Face>(
    cards: Query<UiCard<F>>,
    atlas: Res<Atlas>,
    mut materials: ResMut<Assets<CardMaterial<F>>>,
    mut redraw: MessageWriter<RequestRedraw>,
    mut commands: Commands,
) {
    for (entity, face, motion, node, material) in &cards {
        let size = node.size() * node.inverse_scale_factor();
        if size.min_element() <= 0.0 {
            // Laid out at the end of this frame.
            redraw.write(RequestRedraw);
            continue;
        }
        let mut look = face.look();
        look.foil.amount = motion.foil(look.foil.amount);
        let turned = motion.rotation();
        let pose = Pose {
            right: turned * Vec3::X,
            down: turned * Vec3::Y,
            pointer: motion.pointer(),
            hover: motion.hover(),
        };
        let size = (size - 2.0 * look.bleed).max(Vec2::ONE);
        let now = CardMaterial::new(face, &look, pose, size, &atlas);
        let was = material.map(|material| &material.0);
        if let Some(new) = keep(now, was, &mut materials, &mut redraw) {
            commands.entity(entity).insert(MaterialNode(new));
        }
    }
}

// ---------------------------------------------------------------------------
// In a 3D scene

#[cfg(feature = "mesh")]
mod mesh {
    use super::*;

    impl<F: Face> Material for CardMaterial<F> {
        fn fragment_shader() -> ShaderRef {
            F::shader()
        }

        // Blended so the rounded corners are smooth.
        fn alpha_mode(&self) -> AlphaMode {
            AlphaMode::Blend
        }
    }

    /// The light on a card in a 3D scene, for the game to move: where it
    /// is, from 0 to 1 on each axis, y down, and how bright.
    #[derive(Component, Clone, Copy, Debug, PartialEq)]
    pub struct Light {
        pub pointer: Vec2,
        pub hover: f32,
    }

    impl Default for Light {
        fn default() -> Self {
            Self {
                pointer: Vec2::splat(0.5),
                hover: 0.0,
            }
        }
    }

    /// Draws the cards with the face `F` that are meshes: entities with
    /// the face, a [`Light`], and a `Mesh3d` of a `Rectangle` with the
    /// proportions of its [design](Look::design). The game turns them by
    /// their `Transform`s, or their parents'.
    pub struct MeshCardPlugin<F>(PhantomData<F>);

    impl<F> Default for MeshCardPlugin<F> {
        fn default() -> Self {
            Self(PhantomData)
        }
    }

    impl<F: Face> Plugin for MeshCardPlugin<F> {
        fn build(&self, app: &mut App) {
            add_shared(app);
            app.add_plugins(MaterialPlugin::<CardMaterial<F>>::default())
                .add_systems(
                    PostUpdate,
                    sync_mesh::<F>
                        .in_set(CardSystems::Sync)
                        .after(TransformSystems::Propagate),
                );
        }
    }

    type MeshCard<F> = (
        Entity,
        &'static F,
        &'static Light,
        &'static GlobalTransform,
        Option<&'static MeshMaterial3d<CardMaterial<F>>>,
    );

    fn sync_mesh<F: Face>(
        cards: Query<MeshCard<F>, With<Mesh3d>>,
        atlas: Res<Atlas>,
        mut materials: ResMut<Assets<CardMaterial<F>>>,
        mut redraw: MessageWriter<RequestRedraw>,
        mut commands: Commands,
    ) {
        for (entity, face, light, transform, material) in &cards {
            let look = face.look();
            let pose = Pose {
                right: *transform.right(),
                down: *transform.down(),
                pointer: light.pointer,
                hover: light.hover,
            };
            let size = look.design.unwrap_or(Vec2::ONE);
            let now = CardMaterial::new(face, &look, pose, size, &atlas);
            let was = material.map(|material| &material.0);
            if let Some(new) = keep(now, was, &mut materials, &mut redraw) {
                commands.entity(entity).insert(MeshMaterial3d(new));
            }
        }
    }
}

#[cfg(feature = "mesh")]
pub use mesh::{Light, MeshCardPlugin};

#[cfg(test)]
mod tests {
    use super::*;

    /// The web's uniforms come in sixteens of bytes.
    #[test]
    fn the_uniform_is_a_multiple_of_16_bytes() {
        assert_eq!(CardUniform::min_size().get() % 16, 0);
    }

    /// The fields of `surface.wesl` are those here, in order.
    #[test]
    fn the_shader_has_the_same_uniform() {
        let fields = |source: &str, start: &str| -> Vec<String> {
            let body = &source[source.find(start).unwrap() + start.len()..];
            body[..body.find("\n}").unwrap()]
                .lines()
                .map(str::trim)
                .filter(|line| !line.is_empty() && !line.starts_with("//"))
                .map(|line| line.split(':').next().unwrap().to_owned())
                .collect()
        };
        let shader = fields(include_str!("surface.wesl"), "struct CardUniform {");
        let rust = fields(include_str!("material.rs"), "struct CardUniform {");
        assert_eq!(shader, rust);
    }
}
