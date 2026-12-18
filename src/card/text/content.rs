//! What is printed on each card.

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
