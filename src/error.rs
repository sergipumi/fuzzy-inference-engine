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
    /// A rule refers to a variable or a term that has no degree.
    UnknownTerm {
        /// The name of the variable.
        variable: String,
        /// The name of the term.
        term: String,
    },
    /// No value was given for an input variable.
    MissingInput {
        /// The name of the input variable.
        variable: String,
    },
    /// No rule fired, so the output is undefined.
    NoRuleFired,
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
            Self::UnknownTerm { variable, term } => {
                write!(f, "unknown term `{term}` for variable `{variable}`")
            }
            Self::MissingInput { variable } => {
                write!(f, "no value was given for input variable `{variable}`")
            }
            Self::NoRuleFired => write!(f, "no rule fired, so the output is undefined"),
        }
    }
}

impl std::error::Error for Error {}
