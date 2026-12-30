//! What the foil on a card is: a pattern, where it lies, and how much of it
//! there is.

/// The foils of `foil.wesl`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(u32)]
pub enum Pattern {
    /// Print alone.
    #[default]
    None = 0,
    /// Vertical pillars of the rainbow: a regular holo.
    Pillars = 1,
    /// Brushed metal, struck by one broad band of colour: a reverse holo.
    Brushed = 2,
    /// Stars at several depths over a nebula, tinted with the card's hue.
    Cosmos = 3,
    /// A pastel rainbow over a fine etching.
    Rainbow = 4,
    /// Cut in diamonds, each catching the light on its own: a radiant.
    Diamonds = 5,
    /// All turned to etched gold. Goes well with a
    /// [gilding](Foil::gilding).
    Gold = 6,
}

/// Where the foil lies. It keeps clear of ink everywhere.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(u32)]
pub enum Reach {
    /// Over what the shader says is art.
    #[default]
    Art = 0,
    /// Over the art and the frame.
    ArtAndFrame = 1,
    /// Over everything but the art.
    AroundArt = 2,
    All = 3,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Foil {
    pub pattern: Pattern,
    pub reach: Reach,
    /// How much of the pattern shows, from 0 to 1. A card in the UI eases
    /// to it.
    pub amount: f32,
    /// How fine the pattern is: 1 for a card a few centimetres high, more
    /// for one that fills the screen.
    pub density: f32,
    /// How many times the rainbow goes round.
    pub bands: f32,
    /// Bands of gold light over the art and the frame, from 0 to 1, with
    /// any pattern.
    pub gilding: f32,
}

impl Foil {
    pub const NONE: Foil = Foil::new(Pattern::None);

    /// `pattern` in full, over the art; brushed metal over the frame too.
    pub const fn new(pattern: Pattern) -> Self {
        Self {
            pattern,
            reach: match pattern {
                Pattern::Brushed => Reach::ArtAndFrame,
                _ => Reach::Art,
            },
            amount: 1.0,
            density: 1.0,
            bands: 1.0,
            gilding: 0.0,
        }
    }

    pub const fn reach(mut self, reach: Reach) -> Self {
        self.reach = reach;
        self
    }

    pub const fn amount(mut self, amount: f32) -> Self {
        self.amount = amount;
        self
    }

    pub const fn density(mut self, density: f32) -> Self {
        self.density = density;
        self
    }

    pub const fn bands(mut self, bands: f32) -> Self {
        self.bands = bands;
        self
    }

    pub const fn gilding(mut self, gilding: f32) -> Self {
        self.gilding = gilding;
        self
    }
}

impl Default for Foil {
    fn default() -> Self {
        Self::NONE
    }
}
