//! Pattern: Adapter (and Strategy in a Registry) - the foreign crate `symbios-avatar` behind the maker trait of this crate: one
//! [`SymbiosMaker`] object, key `symbios`, three kinds of being (`humanoid`, `quadruped`, `winged`).
//!
//! The parameters are a table of axes: each axis reads and writes one field of the foreign record and says its unit and its range.
//! Whole numbers only (thousandths of an axis, millimetres of a length), as in the maker trait. The default of an axis is what the
//! foreign crate starts a new record with, never a number of ours (nothing hard-coded). No foreign type is in a public signature.
//!
//! Not in here: drawing (the engine adapter reads the share code), a model writer (slice M4), any rigging beyond the humanoid bone list.

mod axes;
mod code;
mod maker;
mod record;

pub use code::{CodeError, MAX_CODE_CHARS};
pub use maker::SymbiosMaker;
