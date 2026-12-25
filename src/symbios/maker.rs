//! Pattern: Adapter - the symbios generator as a [`FigureGenerator`].

use crate::{
    Being, FigureGenerator, GeneratorText, HumanoidRigger, MakeError, MakeModel, Parameter,
    ParameterKey, Recipe, Rigger, Seed, Unit,
};
use fs_kernel_registry::Keyed;
use symbios_avatar::AvatarRecord;
use symbios_avatar::plan::{Archetype, HumanoidParams, QuadrupedParams, WingedParams};

use super::axes::{Axis, HUMANOID, QUADRUPED, WINGED, value, whole};

/// The symbios maker, key `symbios`.
#[derive(Clone, Copy, Debug, Default)]
pub struct SymbiosMaker;

const SEED_KEY: &str = "seed";

fn axes_of(being: &Being) -> Result<&'static [Axis], MakeError> {
    match being.as_str() {
        "humanoid" => Ok(&HUMANOID),
        "quadruped" => Ok(&QUADRUPED),
        "winged" => Ok(&WINGED),
        _ => Err(MakeError::UnknownBeing(being.clone())),
    }
}

fn blank(being: &Being) -> Result<AvatarRecord, MakeError> {
    let archetype = match being.as_str() {
        "humanoid" => Archetype::Humanoid(HumanoidParams::default()),
        "quadruped" => Archetype::Quadruped(QuadrupedParams::default()),
        "winged" => Archetype::Winged(WingedParams::default()),
        _ => return Err(MakeError::UnknownBeing(being.clone())),
    };
    Ok(AvatarRecord::new(being.as_str(), archetype))
}

fn clamp(axis: &Axis, number: i64) -> i64 {
    let (low, high) = (axis.range)();
    number.clamp(low, high)
}

impl SymbiosMaker {
    /// The foreign record of a recipe: a new record of the kind, the seed, every axis the recipe names.
    fn record(recipe: &Recipe) -> Result<AvatarRecord, MakeError> {
        let axes = axes_of(recipe.being())?;
        let mut record = blank(recipe.being())?;
        for axis in axes {
            if let Some(number) = recipe.value(&ParameterKey::named(axis.key)) {
                (axis.set)(&mut record, value(number));
            }
        }
        record.seed = recipe.value(&ParameterKey::named(SEED_KEY)).unwrap_or(0);
        record.sanitize();
        Ok(record)
    }

    /// The recipe that describes a foreign record.
    pub(crate) fn recipe(being: &Being, record: &AvatarRecord) -> Result<Recipe, MakeError> {
        let mut recipe = Recipe::of(being.clone());
        for axis in axes_of(being)? {
            recipe = recipe.with(
                &ParameterKey::named(axis.key),
                clamp(axis, whole((axis.get)(record))),
            );
        }
        Ok(recipe.with(&ParameterKey::named(SEED_KEY), record.seed.max(0)))
    }
}

impl Keyed for SymbiosMaker {
    fn key(&self) -> &'static str {
        "symbios"
    }
}

impl MakeModel for SymbiosMaker {
    fn beings(&self) -> Vec<Being> {
        ["humanoid", "quadruped", "winged"]
            .iter()
            .map(|b| Being::named(b))
            .collect()
    }

    fn parameters(&self, being: &Being) -> Result<Vec<Parameter>, MakeError> {
        let base = blank(being)?;
        let mut all: Vec<Parameter> = axes_of(being)?
            .iter()
            .map(|axis| {
                let (low, high) = (axis.range)();
                Parameter::new(
                    axis.key,
                    axis.group,
                    axis.unit,
                    low,
                    high,
                    clamp(axis, whole((axis.get)(&base))),
                )
            })
            .collect();
        all.push(Parameter::new(SEED_KEY, "look", Unit::Seed, 0, i64::MAX, 0));
        Ok(all)
    }

    /// The foreign crate's own roll: coherent bodies, not independent axes.
    fn reroll(&self, recipe: &Recipe, seed: Seed) -> Result<Recipe, MakeError> {
        self.check(recipe)?;
        let (number, _) = seed.next();
        let number = i64::try_from(number >> 1).unwrap_or(0);
        let mut record = blank(recipe.being())?;
        record.reroll(number);
        Self::recipe(recipe.being(), &record)
    }

    fn text(&self, recipe: &Recipe) -> Result<GeneratorText, MakeError> {
        self.check(recipe)?;
        GeneratorText::of(Self::record(recipe)?.share_code())
            .ok_or_else(|| MakeError::UnknownBeing(recipe.being().clone()))
    }
}

impl FigureGenerator for SymbiosMaker {
    fn rigger(&self) -> &dyn Rigger {
        &HumanoidRigger
    }
}
