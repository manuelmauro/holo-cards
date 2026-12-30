//! The six cards' foils, after the ones in `pokemon-cards-css`.

use bevy::prelude::*;
use holo_cards::{Pattern, Reach};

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

    /// The foil itself: finer than on a card in a hand, as these are large.
    pub fn foil(self) -> holo_cards::Foil {
        let foil = match self {
            Foil::RegularHolo => holo_cards::Foil::new(Pattern::Pillars).bands(2.0),
            Foil::ReverseHolo => holo_cards::Foil::new(Pattern::Brushed)
                .reach(Reach::AroundArt)
                .bands(2.0),
            Foil::Cosmos => holo_cards::Foil::new(Pattern::Cosmos),
            Foil::RainbowRare => holo_cards::Foil::new(Pattern::Rainbow)
                .reach(Reach::All)
                .bands(1.4),
            Foil::SecretGold => holo_cards::Foil::new(Pattern::Gold)
                .reach(Reach::All)
                .gilding(1.0),
            Foil::Radiant => holo_cards::Foil::new(Pattern::Diamonds).reach(Reach::All),
        };
        foil.density(3.2)
    }

    /// How much of the print's colour is taken away before the foil.
    pub fn fade(self) -> f32 {
        match self {
            Foil::ReverseHolo => 0.3,
            Foil::RainbowRare => 0.35,
            _ => 0.0,
        }
    }

    /// The colour the foil itself is tinted with.
    pub fn hue(self) -> Color {
        match self {
            Foil::Cosmos => Color::srgb(0.70, 0.20, 1.0),
            _ => self.palette()[0],
        }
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
