//! The printed text on the cards.
//!
//! A game hands the [`Atlas`] a [`Sheet`] for each card. The sheets are laid
//! out with Bevy UI and drawn once into an offscreen image, as many as fit.
//! That image is read back, reduced to one channel with mipmaps, and becomes
//! a page the card shaders read as ink: it turns with the card, and the foil
//! keeps clear of it.
//!
//! Until its fonts have loaded and its page is drawn, a few frames later, a
//! card shows no text.

use std::collections::HashMap;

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
    window::RequestRedraw,
};

use crate::{Area, mipmap};

/// The largest a page gets on a side, which any device can draw.
const PAGE: u32 = 4096;
/// Pixels between two sheets, so that they don't run together in the
/// smaller mipmaps.
const GUTTER: u32 = 8;
/// Frames to wait after the text is laid out, so it has reached the image.
const SETTLE_FRAMES: u32 = 3;
/// How often a page that comes back blank is read again. Until the shader
/// that draws text has compiled, which can take a phone seconds, nothing is
/// drawn, and nothing says so.
const RETRIES: u32 = 400;
/// Keeps the text's camera from drawing anything else.
const TEXT_LAYER: usize = 31;

pub(crate) struct PrintPlugin;

impl Plugin for PrintPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Atlas>().add_systems(
            Update,
            (
                start.run_if(not(resource_exists::<Drawing>)),
                request.run_if(resource_exists::<Drawing>),
            )
                .chain(),
        );
    }
}

/// A sheet of text, by a number of the game's choosing.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct SheetId(pub u32);

/// The text of one card.
#[derive(Clone, Debug)]
pub struct Sheet {
    size: Vec2,
    scale: f32,
    lines: Vec<Line>,
}

impl Sheet {
    /// A blank sheet for a card laid out in `size`
    /// ([`Look::design`](crate::Look::design)), printed at `scale` pixels
    /// to a unit: about as many as the card has on screen at its largest.
    pub fn new(size: Vec2, scale: f32) -> Self {
        Self {
            size,
            scale,
            lines: Vec::new(),
        }
    }

    pub fn line(mut self, line: Line) -> Self {
        self.lines.push(line);
        self
    }

    fn pixels(&self) -> UVec2 {
        (self.size * self.scale).ceil().as_uvec2().max(UVec2::ONE)
    }
}

/// Text in one area of a sheet: at its left and vertical centre, on as many
/// lines as it takes, unless told otherwise.
#[derive(Clone, Debug)]
pub struct Line {
    area: Area,
    spans: Vec<Span>,
    justify: Justify,
    align: AlignItems,
    height: f32,
    wrap: bool,
}

#[derive(Clone, Debug)]
struct Span {
    text: String,
    font: Handle<Font>,
    size: f32,
}

impl Line {
    /// `text` in `font`, `size` high in the units of the sheet.
    pub fn new(area: Area, font: &Handle<Font>, size: f32, text: impl Into<String>) -> Self {
        Self {
            area,
            spans: Vec::new(),
            justify: Justify::Left,
            align: AlignItems::Center,
            height: 1.08,
            wrap: true,
        }
        .then(font, size, text)
    }

    /// More text right after it, in another font or size.
    pub fn then(mut self, font: &Handle<Font>, size: f32, text: impl Into<String>) -> Self {
        self.spans.push(Span {
            text: text.into(),
            font: font.clone(),
            size,
        });
        self
    }

    pub fn centered(mut self) -> Self {
        self.justify = Justify::Center;
        self
    }

    /// At the right of its area.
    pub fn right(mut self) -> Self {
        self.justify = Justify::Right;
        self
    }

    /// At the top of its area.
    pub fn top(mut self) -> Self {
        self.align = AlignItems::Start;
        self
    }

    /// At the bottom of its area.
    pub fn bottom(mut self) -> Self {
        self.align = AlignItems::End;
        self
    }

    /// Never broken: text too long for the area runs out of it.
    pub fn unbroken(mut self) -> Self {
        self.wrap = false;
        self
    }

    /// The height of a line, as a factor of the font's.
    pub fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }

    /// Whether there is anything to draw.
    fn is_blank(&self) -> bool {
        self.spans.iter().all(|span| span.text.trim().is_empty())
    }
}

/// The text of all the cards, printed a page at a time.
#[derive(Resource)]
pub struct Atlas {
    blank: Handle<Image>,
    cells: HashMap<SheetId, Cell>,
    waiting: Vec<(SheetId, Sheet)>,
}

/// Where a sheet is: its page, which lives as long as something is on it,
/// and its place there, as UV offset, then size.
#[derive(Clone)]
struct Cell {
    page: Handle<Image>,
    place: Vec4,
}

impl FromWorld for Atlas {
    fn from_world(world: &mut World) -> Self {
        let blank = Image::new_fill(
            Extent3d::default(),
            TextureDimension::D2,
            &[0],
            TextureFormat::R8Unorm,
            RenderAssetUsages::RENDER_WORLD,
        );
        Self {
            blank: world.resource_mut::<Assets<Image>>().add(blank),
            cells: HashMap::new(),
            waiting: Vec::new(),
        }
    }
}

impl Atlas {
    /// Prints a sheet, for the cards whose look names `id`. A sheet printed
    /// again takes the place of the one before, once it is drawn. Sheets
    /// printed in one frame share a page as far as they fit, which is
    /// cheaper than a page for each.
    pub fn print(&mut self, id: SheetId, sheet: Sheet) {
        self.waiting.retain(|(waiting, _)| *waiting != id);
        self.waiting.push((id, sheet));
    }

    /// Forgets a sheet that no card shows any more.
    pub fn forget(&mut self, id: SheetId) {
        self.waiting.retain(|(waiting, _)| *waiting != id);
        self.cells.remove(&id);
    }

    /// Whether the sheet has been drawn.
    pub fn is_printed(&self, id: SheetId) -> bool {
        self.cells.contains_key(&id)
    }

    /// The page and the place on it of a sheet; a blank one until it is
    /// printed.
    pub(crate) fn cell(&self, id: Option<SheetId>) -> (Handle<Image>, Vec4) {
        match id.and_then(|id| self.cells.get(&id)) {
            Some(cell) => (cell.page.clone(), cell.place),
            None => (self.blank.clone(), Vec4::ZERO),
        }
    }
}

// ---------------------------------------------------------------------------
// Packing

/// Puts sheets of these sizes on a page of at most `PAGE` on a side, in
/// rows, the highest first. Returns the page's size, and for each sheet its
/// corner, or `None` if it has to go on another.
fn pack(sizes: &[UVec2]) -> (UVec2, Vec<Option<UVec2>>) {
    let mut order: Vec<usize> = (0..sizes.len()).collect();
    order.sort_by_key(|&at| std::cmp::Reverse(sizes[at].y));
    let mut places = vec![None; sizes.len()];
    let (mut used, mut corner, mut row) = (UVec2::ZERO, UVec2::ZERO, 0);
    for at in order {
        let size = sizes[at];
        if corner.x > 0 && corner.x + size.x > PAGE {
            corner = UVec2::new(0, corner.y + row + GUTTER);
            row = 0;
        }
        if corner.x + size.x > PAGE || corner.y + size.y > PAGE {
            continue;
        }
        places[at] = Some(corner);
        used = used.max(corner + size);
        corner.x += size.x + GUTTER;
        row = row.max(size.y);
    }
    (used, places)
}

// ---------------------------------------------------------------------------
// Drawing

/// The page being drawn: what is on it, and what to clean up.
#[derive(Resource)]
struct Drawing {
    target: Handle<Image>,
    size: UVec2,
    camera: Entity,
    root: Entity,
    sheets: Vec<(SheetId, Rect)>,
    fonts: Vec<Handle<Font>>,
    settled: u32,
    requested: bool,
    retries: u32,
}

/// Text that has to be laid out before the image is read back.
#[derive(Component)]
struct Printed;

/// Starts on a page, if there is anything to print.
fn start(mut commands: Commands, mut atlas: ResMut<Atlas>, mut images: ResMut<Assets<Image>>) {
    if atlas.waiting.is_empty() {
        return;
    }
    let mut waiting = std::mem::take(&mut atlas.waiting);
    waiting.retain(|(id, sheet)| {
        let size = sheet.pixels();
        let fits = size.max_element() <= PAGE;
        if !fits {
            error!("sheet {id:?} is {size} pixels, over the {PAGE} of a page: not printed");
        }
        fits
    });
    let sizes: Vec<UVec2> = waiting.iter().map(|(_, sheet)| sheet.pixels()).collect();
    let (size, places) = pack(&sizes);
    if size == UVec2::ZERO {
        return;
    }

    // sRGB like a camera's own texture: a linear target would need texture
    // view formats, which WebGL2 lacks. The bytes are decoded after reading.
    let mut target = Image::new_target_texture(size.x, size.y, TextureFormat::Rgba8UnormSrgb, None);
    target.texture_descriptor.usage |= TextureUsages::COPY_SRC;
    let target = images.add(target);
    let camera = commands
        .spawn((
            Camera2d,
            Camera {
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
                width: px(size.x),
                height: px(size.y),
                ..default()
            },
            UiTargetCamera(camera),
        ))
        .id();

    let (mut sheets, mut fonts) = (Vec::new(), Vec::new());
    for ((id, sheet), (place, size)) in waiting.into_iter().zip(places.into_iter().zip(sizes)) {
        let Some(corner) = place else {
            atlas.waiting.push((id, sheet));
            continue;
        };
        let cell = commands
            .spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: px(corner.x),
                    top: px(corner.y),
                    width: px(size.x),
                    height: px(size.y),
                    overflow: Overflow::clip(),
                    ..default()
                },
                ChildOf(root),
            ))
            .id();
        for line in sheet.lines.iter().filter(|line| !line.is_blank()) {
            fonts.extend(line.spans.iter().map(|span| span.font.clone()));
            put(&mut commands, cell, &sheet, line);
        }
        // To the units, not to the pixels they were rounded up to.
        let corner = corner.as_vec2();
        let place = Rect::from_corners(corner, corner + sheet.size * sheet.scale);
        sheets.push((id, place));
    }
    commands.insert_resource(Drawing {
        target,
        size,
        camera,
        root,
        sheets,
        fonts,
        settled: 0,
        requested: false,
        retries: 0,
    });
}

fn put(commands: &mut Commands, cell: Entity, sheet: &Sheet, line: &Line) {
    let scale = sheet.scale;
    let across = match line.justify {
        Justify::Center => JustifyContent::Center,
        Justify::Right => JustifyContent::End,
        _ => JustifyContent::Start,
    };
    let area = commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: px((line.area.left + sheet.size.x / 2.0) * scale),
                top: px((line.area.top + sheet.size.y / 2.0) * scale),
                width: px(line.area.width() * scale),
                height: px(line.area.height() * scale),
                align_items: line.align,
                justify_content: across,
                ..default()
            },
            ChildOf(cell),
        ))
        .id();
    let style = |span: &Span| {
        (
            TextFont {
                font: span.font.clone().into(),
                font_size: FontSize::Px(span.size * scale),
                ..default()
            },
            LineHeight::RelativeToFont(line.height),
            TextColor(Color::WHITE),
        )
    };
    let breaks = if line.wrap {
        LineBreak::WordBoundary
    } else {
        LineBreak::NoWrap
    };
    let Some((first, rest)) = line.spans.split_first() else {
        return;
    };
    let text = commands
        .spawn((
            Printed,
            Text::new(&first.text),
            style(first),
            TextLayout::new(line.justify, breaks),
            ChildOf(area),
        ))
        .id();
    for span in rest {
        commands.spawn((TextSpan(span.text.clone()), style(span), ChildOf(text)));
    }
}

/// Once the fonts are in and every line has been laid out, asks for the
/// image to be copied back from the GPU.
fn request(
    mut commands: Commands,
    mut drawing: ResMut<Drawing>,
    fonts: Res<Assets<Font>>,
    texts: Query<&TextLayoutInfo, With<Printed>>,
    mut redraw: MessageWriter<RequestRedraw>,
) {
    // The page is drawn in frames that nothing else may ask for.
    redraw.write(RequestRedraw);
    if drawing.requested
        || !drawing.fonts.iter().all(|font| fonts.contains(font))
        || texts.iter().any(|text| text.glyphs.is_empty())
    {
        return;
    }
    drawing.settled += 1;
    if drawing.settled >= SETTLE_FRAMES {
        drawing.requested = true;
        commands
            .spawn(ReadbackOnce::texture(drawing.target.clone()))
            .observe(finish);
    }
}

/// Turns the image read back into a page, and removes the camera, the UI
/// and the render target; or has it read again, if its text isn't on it yet.
fn finish(
    readback: On<ReadbackComplete>,
    mut commands: Commands,
    mut drawing: ResMut<Drawing>,
    mut atlas: ResMut<Atlas>,
    mut images: ResMut<Assets<Image>>,
) {
    // Every line has a font, so without any the page is meant to be blank.
    if !drawing.fonts.is_empty() && is_black(&readback.data) {
        if drawing.retries < RETRIES {
            drawing.retries += 1;
            drawing.settled = 0;
            drawing.requested = false;
            return;
        }
        warn!("the text of {} cards was never drawn", drawing.sheets.len());
    }
    let page = images.add(page(&readback.data, drawing.size));
    let size = drawing.size.as_vec2();
    for (id, place) in &drawing.sheets {
        let (at, across) = (place.min / size, place.size() / size);
        let cell = Cell {
            page: page.clone(),
            place: Vec4::new(at.x, at.y, across.x, across.y),
        };
        atlas.cells.insert(*id, cell);
    }

    images.remove(&drawing.target);
    commands.entity(drawing.camera).despawn();
    commands.entity(drawing.root).despawn();
    commands.remove_resource::<Drawing>();
}

/// Whether nothing is drawn in an image of RGBA bytes.
fn is_black(data: &[u8]) -> bool {
    data.iter().step_by(4).all(|&red| red == 0)
}

/// A page, `size` in pixels, from the bytes of the image it was drawn in.
fn page(data: &[u8], size: UVec2) -> Image {
    let (width, height) = (size.x as usize, size.y as usize);
    // The target stores sRGB; the shader wants coverage, which is linear.
    let coverage: [u8; 256] = std::array::from_fn(|byte| {
        let linear = Srgba::gamma_function(byte as f32 / 255.0);
        (linear * 255.0).round() as u8
    });
    // Rows may be padded to the GPU's copy alignment.
    let stride = data.len() / height;
    let mut pixels: Vec<u8> = data
        .chunks_exact(stride)
        .flat_map(|row| row[..width * 4].iter().step_by(4))
        .map(|&red| coverage[red as usize])
        .collect();
    let levels = mipmap::add_mip_levels(&mut pixels, size.x, size.y);

    let mut image = Image::new_uninit(
        Extent3d {
            width: size.x,
            height: size.y,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        TextureFormat::R8Unorm,
        RenderAssetUsages::RENDER_WORLD,
    );
    image.data = Some(pixels);
    image.texture_descriptor.mip_level_count = levels;
    // Crisp on a card seen at an angle.
    let mut sampler = ImageSamplerDescriptor::linear();
    sampler.set_anisotropic_filter(8);
    image.sampler = ImageSampler::Descriptor(sampler);
    image
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Sheets of all sizes fit their page and never overlap, gutter and
    /// all; what doesn't fit is left for the next.
    #[test]
    fn sheets_fit_the_page_and_never_overlap() {
        let full = vec![UVec2::new(700, 980); 30];
        let held = vec![UVec2::new(273, 343); 9];
        let sizes: Vec<UVec2> = held.into_iter().chain(full).collect();
        let (page, places) = pack(&sizes);
        assert!(page.max_element() <= PAGE);
        let placed: Vec<Rect> = places
            .iter()
            .zip(&sizes)
            .filter_map(|(place, size)| {
                let corner = (*place)?;
                Some(Rect::from_corners(
                    corner.as_vec2(),
                    (corner + size).as_vec2(),
                ))
            })
            .collect();
        assert!(placed.len() >= 20 && placed.len() < sizes.len());
        for (at, one) in placed.iter().enumerate() {
            assert!(one.max.x <= page.x as f32 && one.max.y <= page.y as f32);
            for other in &placed[at + 1..] {
                let apart = one.inflate(GUTTER as f32 / 2.0 - 0.5);
                assert!(
                    apart
                        .intersect(other.inflate(GUTTER as f32 / 2.0 - 0.5))
                        .is_empty(),
                    "{one:?} {other:?}"
                );
            }
        }
    }

    #[test]
    fn a_page_is_no_larger_than_what_is_on_it() {
        let (page, places) = pack(&[UVec2::new(100, 40)]);
        assert_eq!(
            (page, places),
            (UVec2::new(100, 40), vec![Some(UVec2::ZERO)])
        );
        assert_eq!(pack(&[]).0, UVec2::ZERO);
    }

    /// The rows a GPU pads are read without the padding, and sRGB white is
    /// full coverage.
    #[test]
    fn a_page_is_read_past_the_padding() {
        let row = [[255, 0, 0, 255], [0, 0, 0, 255], [9, 9, 9, 9]].concat();
        let data = [row.clone(), row].concat();
        let image = page(&data, UVec2::new(2, 2));
        assert_eq!(image.data.unwrap()[..4], [255, 0, 255, 0]);
    }

    /// A page read before its text was drawn is read again, not kept.
    #[test]
    fn a_page_without_its_text_is_read_again() {
        let mut world = World::new();
        world.init_resource::<Assets<Image>>();
        world.init_resource::<Atlas>();
        let id = SheetId(3);
        let (camera, root) = (world.spawn_empty().id(), world.spawn_empty().id());
        world.insert_resource(Drawing {
            target: Handle::default(),
            size: UVec2::ONE,
            camera,
            root,
            sheets: vec![(id, Rect::new(0.0, 0.0, 1.0, 1.0))],
            fonts: vec![Handle::default()],
            settled: SETTLE_FRAMES,
            requested: true,
            retries: 0,
        });
        let entity = world.spawn_empty().observe(finish).id();

        let data = vec![0, 0, 0, 255];
        world.trigger(ReadbackComplete { entity, data });
        world.flush();
        assert!(!world.resource::<Atlas>().is_printed(id));
        let drawing = world.resource::<Drawing>();
        assert_eq!((drawing.requested, drawing.settled), (false, 0));

        let data = vec![255, 255, 255, 255];
        world.trigger(ReadbackComplete { entity, data });
        world.flush();
        assert!(world.resource::<Atlas>().is_printed(id));
        assert!(!world.contains_resource::<Drawing>());
    }

    /// A sheet printed again before it is drawn is drawn once, as it was
    /// last.
    #[test]
    fn a_sheet_printed_twice_waits_once() {
        let mut world = World::new();
        world.init_resource::<Assets<Image>>();
        let mut atlas = Atlas::from_world(&mut world);
        let id = SheetId(3);
        atlas.print(id, Sheet::new(Vec2::ONE, 1.0));
        atlas.print(id, Sheet::new(Vec2::ONE, 2.0));
        assert_eq!(atlas.waiting.len(), 1);
        assert_eq!(atlas.waiting[0].1.scale, 2.0);
        assert!(!atlas.is_printed(id));
        assert_eq!(atlas.cell(Some(id)).1, Vec4::ZERO);
    }
}
