//! The foil treatments, after the ones in `pokemon-cards-css`.

use bevy::prelude::*;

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
    pub const ALL: [Foil; 6] = [
        Foil::RegularHolo,
        Foil::ReverseHolo,
        Foil::Cosmos,
        Foil::RainbowRare,
        Foil::SecretGold,
        Foil::Radiant,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Foil::RegularHolo => "Regular Holo",
            Foil::ReverseHolo => "Reverse Holo",
            Foil::Cosmos => "Cosmos Holo",
            Foil::RainbowRare => "Rainbow Rare",
            Foil::SecretGold => "Secret Gold",
            Foil::Radiant => "Radiant",
        }
    }

    /// The `variant` the shader switches on; must match the constants in
    /// `holo_card.wesl`.
    pub fn shader_id(self) -> u32 {
        self as u32
    }

    /// Frame colour, sky colour and ground colour of the card, in sRGB.
    pub fn palette(self) -> [Color; 3] {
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
