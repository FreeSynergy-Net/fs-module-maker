//! Pattern: Strategy in a Registry - a maker is ONE object behind [`MakeModel`]; a model made is data (a [`Recipe`]), never a mesh.
//! Deviation: a maker has two halves joined only by its key - this describing half (no engine, no GPU) and a drawing/writing half
//! in the engine adapter or a model writer.
//!
//! Everything is whole numbers: a slider position, a length, a choice, a seed. A panel of sliders is generated from [`Parameter`]s,
//! so a new maker needs no new form and no new code anywhere else.
//!
//! [`FigureGenerator`] is a kind of [`MakeModel`] that makes beings; the skeleton and the repertoire of a being are the small object
//! [`Rigger`], COMPOSED in (an imported model needs the same rigging to become a character).
//!
//! Not in here: drawing, storage (the sheet of this module), a foreign generator beyond its one wrapper module (`symbios`, behind the feature of that name: no type of the foreign crate is in a public signature).

mod error;
mod figure;
mod maker;
mod names;
mod null;
mod parameter;
mod recipe;
mod rig;

#[cfg(feature = "symbios")]
pub mod symbios;

#[cfg(feature = "conformance")]
pub mod kit;

pub use error::MakeError;
pub use figure::FigureGenerator;
pub use maker::{MakeModel, Makers};
pub use names::{Being, GeneratorText, ParameterKey, Seed};
pub use null::NullMaker;
pub use parameter::{Parameter, Unit};
pub use recipe::Recipe;
pub use rig::{Bone, HumanoidRigger, Rig, Rigger};
