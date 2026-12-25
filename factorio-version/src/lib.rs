pub mod version;
pub mod target;

// Reexported, so we dont have to write the submods.
pub use version::Version;
pub use target::VersionTarget;

use std::error::Error;
use std::fmt::{Display, Formatter};
use std::num::ParseIntError;

#[derive(Debug)]
pub enum ParseError {
    ParseInt(ParseIntError),
    Missing,
}

impl Display for ParseError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        use ParseError::*;
        match self {
            ParseInt(e) => {
                write!(f, "invalid version part: {e}")
            }
            Missing => {
                write!(f, "incomplete version")
            }
        }
    }
}

impl Error for ParseError {}
