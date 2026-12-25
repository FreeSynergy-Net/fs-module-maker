//! Pattern: Strategy in a Registry - the base trait [`MakeModel`] and the registry type of its makers.

use fs_kernel_registry::{Keyed, Registry};

use crate::{Being, GeneratorText, MakeError, Parameter, ParameterKey, Recipe, Seed};

/// Pattern: Strategy (in a Registry) - one way to make a model from a recipe; this is its describing half. Pure: no drawing, no
/// storage, no random source of its own (a seed is a parameter).
pub trait MakeModel: Keyed {
    /// The kinds of being or thing this maker makes; never empty.
    fn beings(&self) -> Vec<Being>;

    /// The parameters of one kind, in the order to show them.
    ///
    /// # Errors
    /// [`MakeError::UnknownBeing`].
    fn parameters(&self, being: &Being) -> Result<Vec<Parameter>, MakeError>;

    /// A new random recipe of the same kind: the same recipe and seed always give the same result.
    ///
    /// # Errors
    /// As [`MakeModel::check`].
    fn reroll(&self, recipe: &Recipe, seed: Seed) -> Result<Recipe, MakeError> {
        self.check(recipe)?;
        let mut seed = seed;
        let mut next = self.start(recipe.being())?;
        for parameter in self.parameters(recipe.being())? {
            let (number, after) = seed.next();
            seed = after;
            let span = u64::try_from(parameter.max().saturating_sub(parameter.min()))
                .unwrap_or(0)
                .saturating_add(1);
            let offset = i64::try_from(number % span).unwrap_or(0);
            next = next.with(parameter.key(), parameter.min().saturating_add(offset));
        }
        Ok(next)
    }

    /// The text the drawing half of this maker reads.
    ///
    /// # Errors
    /// As [`MakeModel::check`].
    fn text(&self, recipe: &Recipe) -> Result<GeneratorText, MakeError>;

    /// The recipe a new model of this kind starts with: every parameter at its default.
    ///
    /// # Errors
    /// [`MakeError::UnknownBeing`].
    fn start(&self, being: &Being) -> Result<Recipe, MakeError> {
        Ok(self
            .parameters(being)?
            .iter()
            .fold(Recipe::of(being.clone()), |r, p| {
                r.with(p.key(), p.default_value())
            }))
    }

    /// Whether the recipe names a known kind and only known parameters inside their ranges.
    ///
    /// # Errors
    /// [`MakeError::UnknownBeing`], [`MakeError::UnknownParameter`], [`MakeError::OutOfRange`].
    fn check(&self, recipe: &Recipe) -> Result<(), MakeError> {
        let parameters = self.parameters(recipe.being())?;
        for (key, value) in recipe.values() {
            let parameter = parameters
                .iter()
                .find(|p| p.key() == key)
                .ok_or_else(|| MakeError::UnknownParameter(key.clone()))?;
            if !parameter.allows(*value) {
                return Err(MakeError::OutOfRange(
                    ParameterKey::named(key.as_str()),
                    *value,
                ));
            }
        }
        Ok(())
    }
}

/// The makers of a program: the one registry type of the object model. A new maker = one object + one `register`.
pub type Makers = Registry<dyn MakeModel>;
