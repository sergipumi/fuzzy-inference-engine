//! A fuzzy inference engine for Rust.
#![forbid(unsafe_code)]
#![deny(missing_docs)]

mod error;
pub mod membership;
pub mod operators;
pub mod rule;
pub mod variable;
pub use error::Error;
