//! Pattern: Strategy (extends [`crate::MakeModel`]) - a maker of beings, with its composed rigger.

use crate::{MakeModel, Rigger};

/// Pattern: Strategy (extends [`MakeModel`]) - a maker whose models are beings: it also says how its beings are rigged. The rigging
/// is COMPOSED in (a [`Rigger`]), not inherited, because an imported model needs the same rigging to become a character.
pub trait FigureGenerator: MakeModel {
    /// The rigger of this generator's beings.
    fn rigger(&self) -> &dyn Rigger;
}
