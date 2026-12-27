//! The error type returned by this crate.
use std::fmt;

/// Errors returned when a fuzzy set is built from invalid parameters.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum Error {
    /// A parameter is NaN or infinite.
    NonFiniteParameter,
    /// The parameters are not in non-decreasing order, such as `a <= b <= c`.
    UnorderedParameters,
    /// The universe of discourse is not a finite range with `min < max`.
    InvalidUniverse,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NonFiniteParameter => {
                write!(f, "membership function parameters must be finite")
            }
            Self::UnorderedParameters => {
                write!(
                    f,
                    "membership function parameters must be in non-decreasing order"
                )
            }
            Self::InvalidUniverse => {
                write!(f, "the universe must be a finite range with min < max")
            }
        }
    }
}

impl std::error::Error for Error {}
