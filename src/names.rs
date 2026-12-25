//! Pattern: Value Object - the small named things a recipe is made of (a being, a parameter name, a seed).

use std::borrow::Cow;
use std::fmt;

/// The kind of being (or thing) a maker makes (`humanoid`, `quadruped`, `box`). Stable: it is stored with the recipe.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Being(Cow<'static, str>);

/// The name of one parameter inside a maker (`height`, `leg.length`). Stable: it is stored with the recipe.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ParameterKey(String);

/// The seed of a random draw: the same seed always gives the same result.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Seed(u64);

impl Being {
    /// A kind of being, by its stable name (outer edge: a stored recipe or a maker's own table).
    #[must_use]
    pub fn named(name: &str) -> Self {
        Self(Cow::Owned(name.to_owned()))
    }

    /// A kind of being with a fixed name, for the constants below (a maker names its kinds once, as constants).
    #[must_use]
    pub const fn fixed(name: &'static str) -> Self {
        Self(Cow::Borrowed(name))
    }

    /// The stable name.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// A labelled box of a given size: the kind of the null maker.
    pub const BOX: Self = Self::fixed("box");
    /// An upright biped.
    pub const HUMANOID: Self = Self::fixed("humanoid");
    /// A four-legged being.
    pub const QUADRUPED: Self = Self::fixed("quadruped");
    /// A winged being.
    pub const WINGED: Self = Self::fixed("winged");
}

impl ParameterKey {
    /// A parameter name (outer edge, as for [`Being::named`]).
    #[must_use]
    pub fn named(name: &str) -> Self {
        Self(name.to_owned())
    }

    /// The stable name.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl Seed {
    /// A seed.
    #[must_use]
    pub fn new(number: u64) -> Self {
        Self(number)
    }

    /// The next whole number of the `SplitMix64` sequence from this seed (a fixed, documented step, so the same seed gives the
    /// same figure on every machine). Returns the number and the seed to continue with.
    #[must_use]
    pub fn next(self) -> (u64, Self) {
        let state = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        (z ^ (z >> 31), Self(state))
    }
}

impl fmt::Display for Being {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl fmt::Display for ParameterKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// The text the drawing half of a maker reads (the share code of a generator, a line of parameters of the null maker). Never empty.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GeneratorText(String);

impl GeneratorText {
    /// A text, or `None` when it is empty (an empty text says nothing to the drawing half).
    #[must_use]
    pub fn of(text: String) -> Option<Self> {
        (!text.is_empty()).then_some(Self(text))
    }

    /// The text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for GeneratorText {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}
