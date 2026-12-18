//! The printed text on the cards.
//!
//! The text of all six cards is laid out with Bevy UI and drawn once into an
//! offscreen image, one cell per card. That image is read back, reduced to
//! one channel with mipmaps, and handed to the card shader, which treats it
//! as ink: dark on the paper, and kept clear of the foil.
//!
//! Until the fonts have loaded and the text has been drawn, the cards show a
//! blank texture and print no text.

mod content;
mod mipmap;

use bevy::{
    asset::RenderAssetUsages,
    camera::{RenderTarget, visibility::RenderLayers},
    core_pipeline::tonemapping::{DebandDither, Tonemapping},
    image::{ImageSampler, ImageSamplerDescriptor},
    prelude::*,
    render::{
        gpu_readback::{ReadbackComplete, ReadbackOnce},
        render_resource::{Extent3d, TextureDimension, TextureFormat, TextureUsages},
    },
    text::{LineHeight, TextLayoutInfo},
};

use content::{CARDS, CardText};

use super::{CARD_H, CARD_W, Foil, material::CardFaces, material::CardMaterial};

/// Resolution of the text: enough for a card that fills most of a 4K screen.
const PX_PER_UNIT: f32 = 400.0;
const CELL: UVec2 = UVec2::new((CARD_W * PX_PER_UNIT) as u32, (CARD_H * PX_PER_UNIT) as u32);
/// Cells in the atlas: three across, two down.
const COLUMNS: u32 = 3;
const ROWS: u32 = Foil::ALL.len().div_ceil(COLUMNS as usize) as u32;
const ATLAS: UVec2 = UVec2::new(CELL.x * COLUMNS, CELL.y * ROWS);

/// Frames to wait after the text is laid out, so it has reached the image.
const SETTLE_FRAMES: u32 = 3;

/// Keeps the text camera from drawing anything else.
const TEXT_LAYER: usize = 31;

pub struct CardTextPlugin;

impl Plugin for CardTextPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<TextAtlas>()
            .add_systems(Startup, start_drawing)
            .add_systems(Update, request_readback.run_if(resource_exists::<Drawing>));
    }
}

/// The texture the card shader reads its text from. It starts out blank.
#[derive(Resource)]
pub struct TextAtlas {
    pub image: Handle<Image>,
}

impl FromWorld for TextAtlas {
    fn from_world(world: &mut World) -> Self {
        let blank = Image::new_fill(
            Extent3d::default(),
            TextureDimension::D2,
            &[0],
            TextureFormat::R8Unorm,
            RenderAssetUsages::RENDER_WORLD,
        );
        Self {
            image: world.resource_mut::<Assets<Image>>().add(blank),
        }
    }
}

/// Where card `index` sits in the atlas: UV offset in `xy`, size in `zw`.
pub fn atlas_cell(index: usize) -> Vec4 {
    let (column, row) = cell_position(index);
    let size = CELL.as_vec2() / ATLAS.as_vec2();
    Vec4::new(column as f32 * size.x, row as f32 * size.y, size.x, size.y)
}

/// Column and row of card `index`'s cell.
fn cell_position(index: usize) -> (u32, u32) {
    (index as u32 % COLUMNS, index as u32 / COLUMNS)
}

/// The text drawing in progress: the image it goes into and what to clean up.
#[derive(Resource)]
struct Drawing {
    target: Handle<Image>,
    camera: Entity,
    root: Entity,
    fonts: Fonts,
    settled: u32,
    requested: bool,
}

#[derive(Clone)]
struct Fonts {
    regular: Handle<Font>,
    bold: Handle<Font>,
    italic: Handle<Font>,
}

/// A text entity whose layout has to be done before the image is read back.
#[derive(Component)]
struct PrintedText;

fn start_drawing(
    mut commands: Commands,
    assets: Res<AssetServer>,
    mut images: ResMut<Assets<Image>>,
) {
    let fonts = Fonts {
        regular: assets.load("fonts/BarlowSemiCondensed-Medium.ttf"),
        bold: assets.load("fonts/BarlowSemiCondensed-Bold.ttf"),
        italic: assets.load("fonts/BarlowSemiCondensed-Italic.ttf"),
    };

    // sRGB like the camera's own texture: a linear target would need texture
    // view formats, which WebGL2 lacks. The bytes are decoded after reading.
    let mut target =
        Image::new_target_texture(ATLAS.x, ATLAS.y, TextureFormat::Rgba8UnormSrgb, None);
    target.texture_descriptor.usage |= TextureUsages::COPY_SRC;
    let target = images.add(target);

    let camera = commands
        .spawn((
            Camera2d,
            Camera {
                // Before the main camera, though nothing depends on it.
                order: -1,
                clear_color: ClearColorConfig::Custom(Color::BLACK),
                ..default()
            },
            RenderTarget::Image(target.clone().into()),
            // Keep the coverage exact: no tone curve, no dithering noise.
            Tonemapping::None,
            DebandDither::Disabled,
            Msaa::Off,
            RenderLayers::layer(TEXT_LAYER),
        ))
        .id();

    let root = commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                width: px(ATLAS.x),
                height: px(ATLAS.y),
                ..default()
            },
            UiTargetCamera(camera),
        ))
        .with_children(|root| {
            for (index, text) in CARDS.iter().enumerate() {
                let (column, row) = cell_position(index);
                root.spawn(Node {
                    position_type: PositionType::Absolute,
                    left: px(column * CELL.x),
                    top: px(row * CELL.y),
                    width: px(CELL.x),
                    height: px(CELL.y),
                    ..default()
                })
                .with_children(|card| print_card(card, text, index, &fonts));
            }
        })
        .id();

    commands.insert_resource(Drawing {
        target,
        camera,
        root,
        fonts,
        settled: 0,
        requested: false,
    });
}

// ---------------------------------------------------------------------------
// Layout
//
// Positions are in card units, as in the shader: the origin at the centre, x
// to the right, y down, the card spanning ±1.25 × ±1.75. They have to match
// the frame, art window and energy symbols that `holo_card.wesl` draws.

/// A box of text: left, top, right and bottom edges in card units.
#[derive(Clone, Copy)]
struct Area {
    left: f32,
    top: f32,
    right: f32,
    bottom: f32,
}

const fn area(left: f32, top: f32, right: f32, bottom: f32) -> Area {
    Area {
        left,
        top,
        right,
        bottom,
    }
}

/// Name bar, between the border and the art window.
const NAME: Area = area(-1.04, -1.62, 0.30, -1.38);
/// HP, up to the type symbol at x 0.98.
const HP: Area = area(0.30, -1.62, 0.87, -1.38);
/// The metal strip under the art.
const INFO: Area = area(-0.90, 0.17, 0.90, 0.26);
/// Attack rows are centred on these heights, like their energy symbols on
/// the left at x -0.98 and -0.80 (`ATTACK_Y` in the shader).
const ATTACK_Y: [f32; 2] = [0.45, 0.88];
/// Weakness, resistance and retreat, under the divider at 1.27.
const STATS_Y: f32 = 1.35;
const FLAVOUR: Area = area(-0.12, 1.42, 1.04, 1.63);
const CREDIT: Area = area(-1.04, 1.42, -0.20, 1.63);

/// Text sizes, in card units.
const NAME_SIZE: f32 = 0.16;
const HP_LABEL_SIZE: f32 = 0.065;
const HP_SIZE: f32 = 0.13;
const INFO_SIZE: f32 = 0.05;
const ATTACK_NAME_SIZE: f32 = 0.115;
const DAMAGE_SIZE: f32 = 0.14;
const ATTACK_TEXT_SIZE: f32 = 0.066;
const STATS_SIZE: f32 = 0.048;
const FLAVOUR_SIZE: f32 = 0.046;
const CREDIT_SIZE: f32 = 0.038;

fn print_card(card: &mut ChildSpawnerCommands, text: &CardText, index: usize, fonts: &Fonts) {
    let regular = |size| font(&fonts.regular, size);
    let bold = |size| font(&fonts.bold, size);
    let italic = |size| font(&fonts.italic, size);

    put(card, NAME, Justify::Left, bold(NAME_SIZE), text.name, []);
    put(
        card,
        HP,
        Justify::Right,
        bold(HP_LABEL_SIZE),
        "HP ",
        [(bold(HP_SIZE), text.hp.to_string())],
    );
    put(
        card,
        INFO,
        Justify::Center,
        italic(INFO_SIZE),
        text.info,
        [],
    );

    for (attack, y) in text.attacks.iter().zip(ATTACK_Y) {
        put(
            card,
            area(-0.62, y - 0.09, 0.62, y + 0.09),
            Justify::Left,
            bold(ATTACK_NAME_SIZE),
            attack.name,
            [],
        );
        put(
            card,
            area(0.62, y - 0.10, 1.02, y + 0.10),
            Justify::Right,
            bold(DAMAGE_SIZE),
            attack.damage,
            [],
        );
        put_wrapped(
            card,
            area(-1.02, y + 0.10, 1.02, y + 0.34),
            regular(ATTACK_TEXT_SIZE),
            attack.text,
        );
    }

    let stats = [
        (
            "weakness  ",
            text.weakness.to_string(),
            -1.02,
            Justify::Left,
        ),
        (
            "resistance  ",
            text.resistance.to_string(),
            -0.34,
            Justify::Center,
        ),
        ("retreat  ", text.retreat.to_string(), 0.34, Justify::Right),
    ];
    for (label, value, left, justify) in stats {
        put(
            card,
            area(left, STATS_Y - 0.05, left + 0.68, STATS_Y + 0.05),
            justify,
            regular(STATS_SIZE),
            label,
            [(bold(STATS_SIZE), value)],
        );
    }

    put_wrapped(card, FLAVOUR, italic(FLAVOUR_SIZE), text.flavour);
    put_wrapped(
        card,
        CREDIT,
        regular(CREDIT_SIZE),
        &format!("Illus. Holo Cards\n{:03}/{:03}", index + 1, CARDS.len()),
    );
}

fn font(handle: &Handle<Font>, size: f32) -> TextFont {
    TextFont {
        font: handle.clone().into(),
        font_size: FontSize::Px(size * PX_PER_UNIT),
        ..default()
    }
}

/// The area's box, in pixels within the card's cell.
fn node(area: Area) -> Node {
    let to_px = |x: f32, half: f32| (x + half) * PX_PER_UNIT;
    let (half_w, half_h) = (CARD_W / 2.0, CARD_H / 2.0);
    Node {
        position_type: PositionType::Absolute,
        left: px(to_px(area.left, half_w)),
        top: px(to_px(area.top, half_h)),
        width: px((area.right - area.left) * PX_PER_UNIT),
        height: px((area.bottom - area.top) * PX_PER_UNIT),
        ..default()
    }
}

/// One line of text, centred vertically in `area`, with optional spans in
/// other fonts after it.
fn put<const N: usize>(
    card: &mut ChildSpawnerCommands,
    area: Area,
    justify: Justify,
    font: TextFont,
    text: &str,
    spans: [(TextFont, String); N],
) {
    let justify_content = match justify {
        Justify::Left => JustifyContent::Start,
        Justify::Center => JustifyContent::Center,
        _ => JustifyContent::End,
    };
    card.spawn(Node {
        align_items: AlignItems::Center,
        justify_content,
        ..node(area)
    })
    .with_children(|line| {
        line.spawn((
            PrintedText,
            Text::new(text),
            font,
            TextColor(Color::WHITE),
            TextLayout::new(justify, LineBreak::NoWrap),
        ))
        .with_children(|text| {
            for (font, span) in spans {
                text.spawn((TextSpan(span), font, TextColor(Color::WHITE)));
            }
        });
    });
}

/// A paragraph that wraps within `area`, from its top-left corner.
fn put_wrapped(card: &mut ChildSpawnerCommands, area: Area, font: TextFont, text: &str) {
    card.spawn(node(area)).with_children(|block| {
        block.spawn((
            PrintedText,
            Text::new(text),
            font,
            LineHeight::RelativeToFont(1.12),
            TextColor(Color::WHITE),
            TextLayout::new(Justify::Left, LineBreak::WordBoundary),
            Node {
                width: percent(100),
                ..default()
            },
        ));
    });
}

// ---------------------------------------------------------------------------
// Reading the text back

/// Once the fonts are in and every line has been laid out, asks for the image
/// to be copied back from the GPU.
fn request_readback(
    mut commands: Commands,
    mut drawing: ResMut<Drawing>,
    assets: Res<AssetServer>,
    texts: Query<&TextLayoutInfo, With<PrintedText>>,
) {
    if drawing.requested {
        return;
    }
    let fonts = &drawing.fonts;
    let fonts_loaded = [&fonts.regular, &fonts.bold, &fonts.italic]
        .into_iter()
        .all(|font| assets.is_loaded_with_dependencies(font));
    let laid_out = !texts.is_empty() && texts.iter().all(|text| !text.glyphs.is_empty());
    if !(fonts_loaded && laid_out) {
        return;
    }

    drawing.settled += 1;
    if drawing.settled >= SETTLE_FRAMES {
        drawing.requested = true;
        commands
            .spawn(ReadbackOnce::texture(drawing.target.clone()))
            .observe(finish_drawing);
    }
}

/// Turns the read-back image into the text atlas and puts it on every card,
/// then removes the camera, the UI and the render target.
fn finish_drawing(
    readback: On<ReadbackComplete>,
    mut commands: Commands,
    drawing: Res<Drawing>,
    mut atlas: ResMut<TextAtlas>,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<CardMaterial>>,
    faces: Query<&CardFaces>,
) {
    let (width, height) = (ATLAS.x as usize, ATLAS.y as usize);
    // The target stores sRGB; the shader wants coverage, which is linear.
    let coverage: [u8; 256] = std::array::from_fn(|byte| {
        let linear = Srgba::gamma_function(byte as f32 / 255.0);
        (linear * 255.0).round() as u8
    });
    // Rows may be padded to the GPU's copy alignment.
    let stride = readback.data.len() / height;
    let mut pixels: Vec<u8> = readback
        .data
        .chunks_exact(stride)
        .flat_map(|row| row[..width * 4].iter().step_by(4))
        .map(|&red| coverage[red as usize])
        .collect();
    let levels = mipmap::add_mip_levels(&mut pixels, ATLAS.x, ATLAS.y);

    let mut image = Image::new(
        Extent3d {
            width: ATLAS.x,
            height: ATLAS.y,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        pixels,
        TextureFormat::R8Unorm,
        RenderAssetUsages::RENDER_WORLD,
    );
    image.texture_descriptor.mip_level_count = levels;
    let mut sampler = ImageSamplerDescriptor::linear();
    // Keeps the text crisp on a card seen at an angle.
    sampler.set_anisotropic_filter(8);
    image.sampler = ImageSampler::Descriptor(sampler);

    atlas.image = images.add(image);
    for face in &faces {
        for handle in [&face.front, &face.back] {
            if let Some(mut material) = materials.get_mut(handle) {
                material.text = atlas.image.clone();
            }
        }
    }

    images.remove(&drawing.target);
    commands.entity(drawing.camera).despawn();
    commands.entity(drawing.root).despawn();
    commands.remove_resource::<Drawing>();
}
