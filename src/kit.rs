//! The rules every [`MakeModel`] keeps, as objects a test runs against ANY maker.
//!
//! Pattern: Specification (in a Registry) - one rule = one object behind [`MakerRule`]; a new rule is one function and one line in
//! [`maker_rules`].

use fs_kernel_registry::{Keyed, Registry};

use crate::{Being, MakeError, MakeModel, ParameterKey, Recipe, Seed};

/// One rule; its key names it in the test output.
pub trait MakerRule: Keyed {
    /// Run the rule.
    ///
    /// # Errors
    /// A text saying what the maker did instead.
    fn check(&self, maker: &dyn MakeModel) -> Result<(), String>;
}

/// A rule as a named function that is run for every kind of being of the maker.
struct Rule(
    &'static str,
    fn(&dyn MakeModel, &Being) -> Result<(), String>,
);

impl Keyed for Rule {
    fn key(&self) -> &str {
        self.0
    }
}

impl MakerRule for Rule {
    fn check(&self, maker: &dyn MakeModel) -> Result<(), String> {
        let beings = maker.beings();
        if beings.is_empty() {
            return Err("no kind of being".into());
        }
        beings
            .iter()
            .try_for_each(|being| (self.1)(maker, being).map_err(|why| format!("{being}: {why}")))
    }
}

/// All rules.
///
/// # Panics
/// Never: the rule keys are distinct.
#[must_use]
pub fn maker_rules() -> Registry<dyn MakerRule> {
    let rules: [Rule; 7] = [
        Rule("parameters-have-distinct-keys", distinct_keys),
        Rule("defaults-inside-ranges", defaults_fit),
        Rule("start-recipe-is-valid-and-has-text", start_passes),
        Rule("same-seed-same-model", same_seed_same_model),
        Rule("refuses-unknown-and-out-of-range", refuses_strangers),
        Rule("refuses-many-unknown-keys-at-once", refuses_many_unknown),
        Rule("an-empty-recipe-says-the-defaults", empty_says_defaults),
    ];
    let mut all: Registry<dyn MakerRule> = Registry::new();
    for rule in rules {
        all.register(Box::new(rule))
            .expect("rule keys are distinct");
    }
    all
}

fn said(no: &MakeError) -> String {
    no.to_string()
}

fn distinct_keys(maker: &dyn MakeModel, being: &Being) -> Result<(), String> {
    let parameters = maker.parameters(being).map_err(|e| said(&e))?;
    let mut keys: Vec<_> = parameters.iter().map(|p| p.key().as_str()).collect();
    keys.sort_unstable();
    keys.dedup();
    if parameters.is_empty() || keys.len() != parameters.len() {
        return Err("no parameters, or a parameter key twice".into());
    }
    Ok(())
}

fn defaults_fit(maker: &dyn MakeModel, being: &Being) -> Result<(), String> {
    for p in maker.parameters(being).map_err(|e| said(&e))? {
        if !p.is_sound() {
            return Err(format!("{}: range, default or choices do not fit", p.key()));
        }
    }
    Ok(())
}

fn start_passes(maker: &dyn MakeModel, being: &Being) -> Result<(), String> {
    let start = maker.start(being).map_err(|e| said(&e))?;
    maker.check(&start).map_err(|e| said(&e))?;
    maker.text(&start).map_err(|e| said(&e))?;
    Ok(())
}

fn same_seed_same_model(maker: &dyn MakeModel, being: &Being) -> Result<(), String> {
    let start = maker.start(being).map_err(|e| said(&e))?;
    let a = maker.reroll(&start, Seed::new(42)).map_err(|e| said(&e))?;
    let b = maker.reroll(&start, Seed::new(42)).map_err(|e| said(&e))?;
    maker
        .check(&a)
        .map_err(|no| format!("a rerolled recipe is refused: {no}"))?;
    if a != b || a.being() != start.being() {
        return Err("the same seed gave two models, or another kind".into());
    }
    Ok(())
}

fn refuses_strangers(maker: &dyn MakeModel, being: &Being) -> Result<(), String> {
    if maker.parameters(&Being::named("no-such-being")).is_ok() {
        return Err("an unknown kind of being was accepted".into());
    }
    let start = maker.start(being).map_err(|e| said(&e))?;
    if maker
        .check(
            &start
                .clone()
                .with(&ParameterKey::named("no-such-parameter"), 0),
        )
        .is_ok()
    {
        return Err("an unknown parameter was accepted".into());
    }
    let bounded = maker
        .parameters(being)
        .map_err(|e| said(&e))?
        .into_iter()
        .find(|p| p.max() < i64::MAX);
    match bounded {
        Some(p) if maker.check(&start.with(p.key(), p.max() + 1)).is_ok() => {
            Err(format!("{}: a value above the range was accepted", p.key()))
        }
        _ => Ok(()),
    }
}

/// A recipe with more keys than the kind has parameters, none of them known: refused, never cut short (the keys are all unknown, as in rule 5; this rule is the many-at-once case).
fn refuses_many_unknown(maker: &dyn MakeModel, being: &Being) -> Result<(), String> {
    let count = maker.parameters(being).map_err(|e| said(&e))?.len();
    let mut recipe = maker.start(being).map_err(|e| said(&e))?;
    for at in 0..=count {
        recipe = recipe.with(&ParameterKey::named(&format!("extra-{at}")), 0);
    }
    if maker.check(&recipe).is_ok() {
        return Err("a recipe with more values than parameters was accepted".into());
    }
    Ok(())
}

/// A recipe with no values is every parameter at its default (`Recipe` says so): its text is the text of the start recipe, never a refusal.
fn empty_says_defaults(maker: &dyn MakeModel, being: &Being) -> Result<(), String> {
    let start = maker.start(being).map_err(|e| said(&e))?;
    let empty = Recipe::of(being.clone());
    let from_empty = maker.text(&empty).map_err(|e| said(&e))?;
    let from_start = maker.text(&start).map_err(|e| said(&e))?;
    if from_empty != from_start {
        return Err("the text of an empty recipe is not the text of its defaults".into());
    }
    Ok(())
}
