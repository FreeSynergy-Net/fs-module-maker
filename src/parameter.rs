//! Pattern: Value Object - one settable parameter, enough to draw its control and to check a value.

use crate::ParameterKey;

/// What the whole number of a parameter means. A small closed set, read in one place (the parameter panel).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Unit {
    /// A position between two extremes, in thousandths (0..1000 or -1000..1000). Shown as a slider.
    Thousandth,
    /// A length in millimetres. Shown as a slider with the length.
    Millimetre,
    /// One of the parameter's choices, by position. Shown as a choice.
    Choice,
    /// A seed for something random. Shown as "new random" and a number field.
    Seed,
}

/// One parameter of a kind of being: enough to draw its control and to check a value.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Parameter {
    key: ParameterKey,
    group: String,
    unit: Unit,
    min: i64,
    max: i64,
    default: i64,
    choices: Vec<String>,
}

impl Parameter {
    /// A parameter with a range. `min` above `max` or a default outside is a fault of the maker, found by the kit.
    #[must_use]
    pub fn new(key: &str, group: &str, unit: Unit, min: i64, max: i64, default: i64) -> Self {
        Self {
            key: ParameterKey::named(key),
            group: group.to_owned(),
            unit,
            min,
            max,
            default,
            choices: Vec::new(),
        }
    }

    /// A choice parameter: a value is a position in `choices`; the range follows from them.
    #[must_use]
    pub fn choice(key: &str, group: &str, choices: &[&str], default: i64) -> Self {
        let last = i64::try_from(choices.len())
            .unwrap_or(i64::MAX)
            .saturating_sub(1);
        Self {
            choices: choices.iter().map(|c| (*c).to_owned()).collect(),
            ..Self::new(key, group, Unit::Choice, 0, last, default)
        }
    }

    /// The name inside the maker.
    #[must_use]
    pub fn key(&self) -> &ParameterKey {
        &self.key
    }

    /// The group it is shown under (`body`, `head`, `coat`); the panel shows groups in the order they first appear.
    #[must_use]
    pub fn group(&self) -> &str {
        &self.group
    }

    /// What the number means.
    #[must_use]
    pub fn unit(&self) -> Unit {
        self.unit
    }

    /// The smallest allowed value.
    #[must_use]
    pub fn min(&self) -> i64 {
        self.min
    }

    /// The largest allowed value.
    #[must_use]
    pub fn max(&self) -> i64 {
        self.max
    }

    /// The value a new recipe starts with.
    #[must_use]
    pub fn default_value(&self) -> i64 {
        self.default
    }

    /// For [`Unit::Choice`]: the names of the choices.
    #[must_use]
    pub fn choices(&self) -> &[String] {
        &self.choices
    }

    /// Whether `value` is allowed.
    #[must_use]
    pub fn allows(&self, value: i64) -> bool {
        (self.min..=self.max).contains(&value)
    }

    /// Whether range, default and choices fit each other.
    #[must_use]
    pub fn is_sound(&self) -> bool {
        let choices_fit = self.unit != Unit::Choice
            || i64::try_from(self.choices.len()).is_ok_and(|n| self.min == 0 && self.max == n - 1);
        self.min <= self.max && self.allows(self.default) && choices_fit
    }
}
