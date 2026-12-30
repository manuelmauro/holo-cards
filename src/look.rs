//! A card's face, as a game describes it.

use bevy::{
    prelude::*,
    reflect::TypePath,
    render::render_resource::{ShaderSize, ShaderType, encase::internal::WriteInto},
    shader::ShaderRef,
};

use crate::{Foil, SheetId};

/// How many areas of a layout the shader is told.
pub const MAX_REGIONS: usize = 12;

/// A rectangle on a card, in the units it is laid out in: from the card's
/// centre, y down, as the shader has them.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Area {
    pub left: f32,
    pub top: f32,
    pub right: f32,
    pub bottom: f32,
}

impl Area {
    pub const fn new(left: f32, top: f32, right: f32, bottom: f32) -> Self {
        Self {
            left,
            top,
            right,
            bottom,
        }
    }

    /// `half` as far to each side of `x`, `y`.
    pub const fn around(x: f32, y: f32, half_width: f32, half_height: f32) -> Self {
        Self::new(
            x - half_width,
            y - half_height,
            x + half_width,
            y + half_height,
        )
    }

    pub const fn width(self) -> f32 {
        self.right - self.left
    }

    pub const fn height(self) -> f32 {
        self.bottom - self.top
    }

    /// Its centre, then its half-size: `xy` and `zw` in the shader.
    pub(crate) fn region(self) -> Vec4 {
        Vec4::new(
            self.left + self.right,
            self.top + self.bottom,
            self.width(),
            self.height(),
        ) / 2.0
    }
}

/// A line drawn along a card's outline, and into what its shader says is
/// its frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Edge {
    /// How much it covers is its alpha.
    pub color: Color,
    /// In the units the card is laid out in.
    pub width: f32,
    /// The length of a dash and the gap after it; 0 for a solid line.
    pub dash: f32,
}

impl Edge {
    pub const NONE: Edge = Edge {
        color: Color::NONE,
        width: 0.0,
        dash: 0.0,
    };
}

/// How a card looks now. [`Face::look`] is asked for it every frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Look {
    /// The size the card is laid out in, in units of the game's choosing;
    /// `None` for a card in the UI whose units are its own dp, whatever its
    /// size.
    pub design: Option<Vec2>,
    /// The radius of its corners, in those units.
    pub radius: f32,
    /// The areas of its layout, in `card.regions` in the shader: at most
    /// [`MAX_REGIONS`].
    pub regions: &'static [Area],
    /// Its text, printed by the [`Atlas`](crate::Atlas).
    pub sheet: Option<SheetId>,
    /// The card's own colour, for its shader and some foils to tint with.
    pub hue: Color,
    pub foil: Foil,
    /// Sets its flakes apart from those of other cards.
    pub seed: f32,
    pub edge: Edge,
    /// 1, or less for a card that is spent: it loses its colour, then its
    /// light.
    pub strength: f32,
    /// How far around the card its glow and shadow reach, in dp, in the
    /// UI. A tilted card's edges need some of it too.
    pub bleed: f32,
    /// The light around the card, in the UI.
    pub glow: Color,
    /// How dark the shadow under it is, from 0 to 1, in the UI.
    pub shadow: f32,
}

impl Default for Look {
    fn default() -> Self {
        Self {
            design: None,
            radius: 7.0,
            regions: &[],
            sheet: None,
            hue: Color::srgb(0.5, 0.5, 0.5),
            foil: Foil::NONE,
            seed: 0.0,
            edge: Edge::NONE,
            strength: 1.0,
            bleed: 14.0,
            glow: Color::NONE,
            shadow: 0.55,
        }
    }
}

/// What is on a card. A game has a component for each kind of card with a
/// shader of its own; one kind can have many layouts.
pub trait Face: Component + Clone + TypePath {
    /// Sent to the shader beside what the crate itself sends, as the
    /// uniform at binding 3 of the material's group. The web wants it a
    /// multiple of 16 bytes.
    type Data: ShaderType + ShaderSize + WriteInto + Clone + PartialEq + Send + Sync + 'static;

    /// The WESL shader that draws it; see the crate's documentation.
    fn shader() -> ShaderRef;

    fn look(&self) -> Look;

    fn data(&self) -> Self::Data;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_region_is_a_centre_and_a_half_size() {
        let area = Area::around(3.0, -44.0, 109.0, 82.0);
        assert_eq!(area.region(), Vec4::new(3.0, -44.0, 109.0, 82.0));
        assert_eq!((area.width(), area.height()), (218.0, 164.0));
    }
}
