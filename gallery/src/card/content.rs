//! What is printed on each card, and where: the layout is in hundredths of
//! the card's size in the world, from its centre, y down.

use bevy::prelude::*;
use holo_cards::{Area, Line, Sheet};

use super::DESIGN;

/// Pixels to a unit: enough for a card that fills most of a 4K screen.
const SCALE: f32 = 4.0;

/// The areas the shader draws in, by their numbers there.
pub const REGIONS: [Area; 7] = [
    // The art window.
    Area::around(0.0, -62.0, 106.0, 74.0),
    INFO,
    // The line above weakness, resistance and retreat.
    Area::around(0.0, 127.0, 102.0, 0.6),
    // The type symbol, after the HP.
    Area::around(98.0, -150.0, 8.5, 8.5),
    // What the attacks cost: one symbol, then two.
    Area::around(-98.0, ATTACK_Y[0], 7.5, 7.5),
    Area::around(-98.0, ATTACK_Y[1], 7.5, 7.5),
    Area::around(-80.0, ATTACK_Y[1], 7.5, 7.5),
];

/// Name bar, between the border and the art window.
const NAME: Area = Area::new(-104.0, -162.0, 30.0, -138.0);
/// HP, up to the type symbol.
const HP: Area = Area::new(30.0, -162.0, 87.0, -138.0);
/// The metal strip under the art.
const INFO: Area = Area::new(-90.0, 17.0, 90.0, 26.0);
/// The attacks' rows are centred on these heights.
const ATTACK_Y: [f32; 2] = [45.0, 88.0];
/// Weakness, resistance and retreat.
const STATS_Y: f32 = 135.0;
const FLAVOUR: Area = Area::new(-12.0, 142.0, 104.0, 163.0);
const CREDIT: Area = Area::new(-104.0, 142.0, -20.0, 163.0);

/// The faces the cards are printed in.
#[derive(Resource)]
pub struct Fonts {
    regular: Handle<Font>,
    bold: Handle<Font>,
    italic: Handle<Font>,
}

impl FromWorld for Fonts {
    fn from_world(world: &mut World) -> Self {
        let assets = world.resource::<AssetServer>();
        Self {
            regular: assets.load("fonts/BarlowSemiCondensed-Medium.ttf"),
            bold: assets.load("fonts/BarlowSemiCondensed-Bold.ttf"),
            italic: assets.load("fonts/BarlowSemiCondensed-Italic.ttf"),
        }
    }
}

/// The text of card `index`.
pub fn sheet(index: usize, fonts: &Fonts) -> Sheet {
    let Fonts {
        regular,
        bold,
        italic,
    } = fonts;
    let text = &CARDS[index];
    let hp = Line::new(HP, bold, 6.5, "HP ").then(bold, 13.0, text.hp.to_string());
    let mut sheet = Sheet::new(DESIGN, SCALE)
        .line(Line::new(NAME, bold, 16.0, text.name).unbroken())
        .line(hp.right().unbroken())
        .line(
            Line::new(INFO, italic, 5.0, text.info)
                .centered()
                .unbroken(),
        );
    for (attack, y) in text.attacks.iter().zip(ATTACK_Y) {
        let name = Area::new(-62.0, y - 9.0, 62.0, y + 9.0);
        let damage = Area::new(62.0, y - 10.0, 102.0, y + 10.0);
        let what = Area::new(-102.0, y + 10.0, 102.0, y + 34.0);
        sheet = sheet
            .line(Line::new(name, bold, 11.5, attack.name).unbroken())
            .line(
                Line::new(damage, bold, 14.0, attack.damage)
                    .right()
                    .unbroken(),
            )
            .line(
                Line::new(what, regular, 6.6, attack.text)
                    .top()
                    .height(1.12),
            );
    }
    let stat = |left: f32, label: &str, value: String| {
        let area = Area::new(left, STATS_Y - 5.0, left + 68.0, STATS_Y + 5.0);
        Line::new(area, regular, 4.8, label)
            .then(bold, 4.8, value)
            .unbroken()
    };
    let credit = format!("Illus. Holo Cards\n{:03}/{:03}", index + 1, CARDS.len());
    sheet
        .line(stat(-102.0, "weakness  ", text.weakness.into()))
        .line(stat(-34.0, "resistance  ", text.resistance.into()).centered())
        .line(stat(34.0, "retreat  ", text.retreat.to_string()).right())
        .line(
            Line::new(FLAVOUR, italic, 4.6, text.flavour)
                .top()
                .height(1.12),
        )
        .line(Line::new(CREDIT, regular, 3.8, credit).top().height(1.12))
}

/// The words on one card, in the order they appear from top to bottom.
pub struct CardText {
    pub name: &'static str,
    pub hp: u32,
    /// The line in the strip under the art.
    pub info: &'static str,
    pub attacks: [Attack; 2],
    pub weakness: &'static str,
    pub resistance: &'static str,
    pub retreat: u32,
    pub flavour: &'static str,
}

pub struct Attack {
    pub name: &'static str,
    pub damage: &'static str,
    pub text: &'static str,
}

/// One card per foil, in the order of `Foil::ALL`.
pub const CARDS: [CardText; 6] = [
    CardText {
        name: "Emberlynx",
        hp: 90,
        info: "Basic  ·  Ember Cat  ·  Ht 0.9 m  ·  Wt 14 kg",
        attacks: [
            Attack {
                name: "Kindle",
                damage: "20",
                text: "Attach a Fire energy card from your discard pile to this card.",
            },
            Attack {
                name: "Cinder Pounce",
                damage: "60",
                text: "Flip a coin. If heads, your opponent's active card is now Burned.",
            },
        ],
        weakness: "Water ×2",
        resistance: "—",
        retreat: 1,
        flavour: "It naps in warm ash and wakes only when its tail throws a spark.",
    },
    CardText {
        name: "Mossling",
        hp: 70,
        info: "Basic  ·  Moss Sprite  ·  Ht 0.4 m  ·  Wt 3 kg",
        attacks: [
            Attack {
                name: "Dew Drop",
                damage: "10",
                text: "Heal 20 damage from this card.",
            },
            Attack {
                name: "Vine Lash",
                damage: "40",
                text: "Discard an energy card attached to your opponent's active card.",
            },
        ],
        weakness: "Fire ×2",
        resistance: "Water −30",
        retreat: 1,
        flavour: "The moss on its back grows in the shape of the forest it hatched in.",
    },
    CardText {
        name: "Nebulith",
        hp: 120,
        info: "Stage 1  ·  Comet Golem  ·  Ht 2.1 m  ·  Wt 310 kg",
        attacks: [
            Attack {
                name: "Starfall",
                damage: "30",
                text: "This attack also does 10 damage to each of your opponent's benched cards.",
            },
            Attack {
                name: "Event Horizon",
                damage: "100",
                text: "This card can't attack during your next turn.",
            },
        ],
        weakness: "Metal ×2",
        resistance: "—",
        retreat: 3,
        flavour: "Some say it fell with a comet. On clear nights it still hums.",
    },
    CardText {
        name: "Prismalune",
        hp: 210,
        info: "Stage 2  ·  Prism Moth  ·  Ht 1.3 m  ·  Wt 8 kg",
        attacks: [
            Attack {
                name: "Refract",
                damage: "50",
                text: "Choose 1 of your opponent's benched cards. This attack does 50 damage to it instead.",
            },
            Attack {
                name: "Spectrum Burst",
                damage: "180",
                text: "Discard all energy from this card.",
            },
        ],
        weakness: "Metal ×2",
        resistance: "Fighting −30",
        retreat: 2,
        flavour: "Its wings split moonlight into colours no one has named yet.",
    },
    CardText {
        name: "Aurelion",
        hp: 250,
        info: "Stage 2  ·  Gilded Lion  ·  Ht 2.4 m  ·  Wt 420 kg",
        attacks: [
            Attack {
                name: "Gilded Guard",
                damage: "60",
                text: "During your opponent's next turn, this card takes 50 less damage from attacks.",
            },
            Attack {
                name: "Sovereign Roar",
                damage: "220",
                text: "Discard 2 energy from this card.",
            },
        ],
        weakness: "Fire ×2",
        resistance: "Grass −30",
        retreat: 3,
        flavour: "Old kings struck its likeness on their coins. It never asked them to.",
    },
    CardText {
        name: "Glacielle",
        hp: 160,
        info: "Stage 1  ·  Frost Swan  ·  Ht 1.6 m  ·  Wt 42 kg",
        attacks: [
            Attack {
                name: "Frost Veil",
                damage: "40",
                text: "Your opponent's active card is now Asleep.",
            },
            Attack {
                name: "Diamond Dust",
                damage: "130",
                text: "Flip 2 coins. This attack does 30 more damage for each heads.",
            },
        ],
        weakness: "Metal ×2",
        resistance: "—",
        retreat: 2,
        flavour: "Where it lands, the lake freezes in rings, one for every wingbeat.",
    },
];
