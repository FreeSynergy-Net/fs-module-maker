//! Pattern: Value Object - a model as data, the parameters of one model.

use crate::{Being, ParameterKey};

/// The parameters of one model. This - not a mesh - is what is stored, sent and shared; the same recipe always gives the same
/// model. A parameter that is not named has its default.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Recipe {
    being: Being,
    values: Vec<(ParameterKey, i64)>,
}

impl Recipe {
    /// An empty recipe of a kind of being (every parameter at its default).
    #[must_use]
    pub fn of(being: Being) -> Self {
        Self {
            being,
            values: Vec::new(),
        }
    }

    /// The kind of being.
    #[must_use]
    pub fn being(&self) -> &Being {
        &self.being
    }

    /// Parameter and value, in the order they were set.
    #[must_use]
    pub fn values(&self) -> &[(ParameterKey, i64)] {
        &self.values
    }

    /// The value of `key`, if the recipe names it.
    #[must_use]
    pub fn value(&self, key: &ParameterKey) -> Option<i64> {
        self.values.iter().find(|(k, _)| k == key).map(|(_, v)| *v)
    }

    /// The same recipe with `key` set to `value`.
    #[must_use]
    pub fn with(mut self, key: &ParameterKey, value: i64) -> Self {
        match self.values.iter_mut().find(|(k, _)| k == key) {
            Some(entry) => entry.1 = value,
            None => self.values.push((key.clone(), value)),
        }
        self
    }
}
