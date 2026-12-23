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
        }
    }
}

impl std::error::Error for Error {}
