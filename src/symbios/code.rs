//! Pattern: Parse, don't validate - the share code is untrusted text; it is read once, here, into a recipe, or refused.

use std::fmt;

use crate::{Being, Recipe};
use symbios_avatar::AvatarRecord;
use symbios_avatar::plan::Archetype;

use super::maker::SymbiosMaker;

/// The longest share code read, in characters. A security floor, not a setting: a real code is a few hundred characters, so a longer
/// text is refused before it reaches the foreign decoder.
pub const MAX_CODE_CHARS: usize = 2048;

/// The longest foreign error text kept in [`CodeError::Malformed`], in characters (one line, for the log).
const MAX_WHY_CHARS: usize = 200;

/// One character is at most this many bytes in UTF-8: a text longer than `MAX_CODE_CHARS` times this is too long before any character is counted.
const MAX_CHAR_BYTES: usize = 4;

/// Why a share code was refused.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum CodeError {
    /// The text is longer than [`MAX_CODE_CHARS`].
    TooLong,
    /// The foreign decoder did not accept it (bad character, checksum, version or payload); its words are kept for the log.
    Malformed(String),
    /// The code describes a kind of being this maker does not make.
    UnknownKind,
}

impl fmt::Display for CodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TooLong => f.write_str("symbios-code-too-long"),
            Self::Malformed(why) => write!(f, "symbios-code-malformed: {why}"),
            Self::UnknownKind => f.write_str("symbios-code-unknown-kind"),
        }
    }
}

impl std::error::Error for CodeError {}

impl SymbiosMaker {
    /// The recipe a share code describes, with every axis inside its range.
    ///
    /// # Errors
    /// [`CodeError`].
    pub fn recipe_of_code(&self, code: &str) -> Result<Recipe, CodeError> {
        if code.len() > MAX_CODE_CHARS * MAX_CHAR_BYTES || code.chars().count() > MAX_CODE_CHARS {
            return Err(CodeError::TooLong);
        }
        let record = AvatarRecord::from_share_code("code", code)
            .map_err(|e| CodeError::Malformed(one_line(&e.to_string())))?;
        let being = match record.archetype {
            Archetype::Humanoid(_) => "humanoid",
            Archetype::Quadruped(_) => "quadruped",
            Archetype::Winged(_) => "winged",
            Archetype::Unknown { .. } => return Err(CodeError::UnknownKind),
        };
        Self::recipe(&Being::named(being), &record).map_err(|_| CodeError::UnknownKind)
    }
}

/// The foreign error text as ONE line of at most [`MAX_WHY_CHARS`] characters: the first line, cut, never the whole foreign text in a log.
fn one_line(text: &str) -> String {
    text.lines()
        .next()
        .unwrap_or_default()
        .chars()
        .take(MAX_WHY_CHARS)
        .collect()
}
