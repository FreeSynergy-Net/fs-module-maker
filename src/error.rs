//! Pattern: Value Object - one refusal type for every maker, with a stable code per reason.

use std::fmt;

use crate::{Being, ParameterKey};

/// Why a maker refused. The code is stable (`code`); the module turns it into its refusal.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum MakeError {
    /// The maker does not make this kind of being.
    UnknownBeing(Being),
    /// The kind of being has no such parameter.
    UnknownParameter(ParameterKey),
    /// The value is outside the range of the parameter.
    OutOfRange(ParameterKey, i64),
    /// The kind of being has no skeleton here.
    NotRiggable(Being),
    /// The kind of being has no parameters, so there is no text to say (a maker with an empty parameter list).
    NoText(Being),
}

impl MakeError {
    /// The stable code for messages.
    #[must_use]
    pub fn code(&self) -> &'static str {
        match self {
            Self::UnknownBeing(_) => "maker-unknown-being",
            Self::UnknownParameter(_) => "maker-unknown-parameter",
            Self::OutOfRange(..) => "maker-out-of-range",
            Self::NotRiggable(_) => "maker-not-riggable",
            Self::NoText(_) => "maker-no-text",
        }
    }
}

impl fmt::Display for MakeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownBeing(b) | Self::NotRiggable(b) | Self::NoText(b) => {
                write!(f, "{}: {b}", self.code())
            }
            Self::UnknownParameter(k) => write!(f, "{}: {k}", self.code()),
            Self::OutOfRange(k, v) => write!(f, "{}: {k}={v}", self.code()),
        }
    }
}

impl std::error::Error for MakeError {}
