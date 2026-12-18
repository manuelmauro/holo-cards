//! Where the cards and the camera go for the viewport's shape: three columns
//! when it is wide, two when it is tall, with the camera far enough back that
//! the grid fits, and an inspected card as large as fits on screen.

use bevy::prelude::*;

use crate::{
    AppSystems,
    camera::FOV,
    card::{CARD_H, CARD_W, Card, Foil},
};

/// Distance between card centres in the grid.
const GRID_STEP: Vec2 = Vec2::new(3.1, 4.0);
/// Room around the grid, as a factor of its half-size.
const GRID_MARGIN: f32 = 1.3;
/// How much of the screen an inspected card fills, along its tighter axis.
const FOCUS_FILL: f32 = 0.62;

pub struct LayoutPlugin;

impl Plugin for LayoutPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Layout>()
            .add_systems(Update, layout_cards.in_set(AppSystems::Layout));
    }
}

/// The layout for the current viewport.
#[derive(Resource, Default)]
pub struct Layout {
    /// The viewport size it was made for, in logical pixels.
    pub size: Vec2,
    /// Where an inspected card goes.
    pub focus_pos: Vec3,
}

/// A grid of cards and the camera distances that frame it.
#[derive(Debug, PartialEq)]
struct GridPlan {
    cols: usize,
    rows: usize,
    /// How far the camera sits from the grid's plane.
    camera_distance: f32,
    /// How far from the camera an inspected card goes.
    focus_distance: f32,
}

impl GridPlan {
    fn new(aspect: f32, count: usize) -> Self {
        let tan = (FOV / 2.0).tan();
        let cols = if aspect < 1.0 { 2 } else { 3 };
        let rows = count.div_ceil(cols);

        let half_extent = Vec2::new(
            (cols - 1) as f32 * GRID_STEP.x + CARD_W,
            (rows - 1) as f32 * GRID_STEP.y + CARD_H,
        ) / 2.0
            * GRID_MARGIN;
        let camera_distance = (half_extent.y / tan).max(half_extent.x / (tan * aspect));
        let focus_distance =
            (CARD_H / 2.0 / (FOCUS_FILL * tan)).max(CARD_W / 2.0 / (FOCUS_FILL * tan * aspect));

        Self {
            cols,
            rows,
            camera_distance,
            focus_distance,
        }
    }

    /// Where card `index` rests, centred on the origin, filling rows first.
    fn home(&self, index: usize) -> Vec3 {
        let (col, row) = (index % self.cols, index / self.cols);
        Vec3::new(
            (col as f32 - (self.cols - 1) as f32 / 2.0) * GRID_STEP.x,
            ((self.rows - 1) as f32 / 2.0 - row as f32) * GRID_STEP.y,
            0.0,
        )
    }
}

/// Lays the cards out and moves the camera whenever the viewport changes size.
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

    let plan = GridPlan::new(size.x / size.y, Foil::ALL.len());
    camera_transform.translation = Vec3::new(0.0, 0.0, plan.camera_distance);
    layout.focus_pos = Vec3::new(0.0, 0.0, plan.camera_distance - plan.focus_distance);

    for mut card in &mut cards {
        card.home = plan.home(card.index);
        // Jump rather than fly: on the web the window starts at a default size
        // and is resized to the page a few frames later.
        card.pos.value = card.home;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const COUNT: usize = Foil::ALL.len();

    /// Whether a card centred at `center` is entirely in view, for a camera
    /// `distance` away with the given aspect ratio.
    fn in_view(center: Vec3, distance: f32, aspect: f32) -> bool {
        let half_height = distance * (FOV / 2.0).tan();
        let half_width = half_height * aspect;
        center.x.abs() + CARD_W / 2.0 <= half_width && center.y.abs() + CARD_H / 2.0 <= half_height
    }

    #[test]
    fn wide_screens_get_three_columns_and_tall_ones_two() {
        assert_eq!(GridPlan::new(16.0 / 9.0, COUNT).cols, 3);
        assert_eq!(GridPlan::new(9.0 / 19.5, COUNT).cols, 2);
        assert_eq!(GridPlan::new(9.0 / 19.5, COUNT).rows, 3);
    }

    #[test]
    fn every_card_is_in_view() {
        for aspect in [21.0 / 9.0, 16.0 / 9.0, 1.0, 3.0 / 4.0, 9.0 / 19.5] {
            let plan = GridPlan::new(aspect, COUNT);
            for index in 0..COUNT {
                let home = plan.home(index);
                assert!(
                    in_view(home, plan.camera_distance, aspect),
                    "card {index} cut off at aspect {aspect}"
                );
            }
        }
    }

    #[test]
    fn an_inspected_card_fits_on_screen() {
        for aspect in [21.0 / 9.0, 16.0 / 9.0, 1.0, 9.0 / 19.5] {
            let plan = GridPlan::new(aspect, COUNT);
            assert!(in_view(Vec3::ZERO, plan.focus_distance, aspect));
            // And sits in front of the grid.
            assert!(plan.focus_distance < plan.camera_distance);
        }
    }

    #[test]
    fn the_grid_is_centred() {
        let plan = GridPlan::new(16.0 / 9.0, COUNT);
        let sum: Vec3 = (0..COUNT).map(|i| plan.home(i)).sum();
        assert!(sum.length() < 1e-4);
    }
}
