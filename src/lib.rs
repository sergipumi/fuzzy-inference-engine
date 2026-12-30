//! A fuzzy inference engine with Mamdani systems.
//!
//! Fuzzy logic describes values with words, such as "cold" or "hot", and lets a value
//! belong to each word to a degree between 0 and 1. A fuzzy inference system turns crisp
//! inputs into a crisp output by applying IF-THEN rules written with those words.
//!
//! # Features
//!
//! - Triangular and trapezoidal membership functions, behind the
//!   [`MembershipFunction`](membership::MembershipFunction) trait.
//! - [Linguistic variables](variable::LinguisticVariable) with named terms.
//! - [Rules](rule::Rule) combined with Zadeh operators: AND is the minimum,
//!   OR is the maximum and NOT is `1 - x`.
//! - [Mamdani inference](mamdani::Mamdani) with centroid defuzzification.
//!
//! # Example
//!
//! A fan that spins faster when it is hot:
//!
//! ```
//! use std::collections::HashMap;
//!
//! use fuzzy_inference_engine::mamdani::Mamdani;
//! use fuzzy_inference_engine::membership::Triangular;
//! use fuzzy_inference_engine::rule::{Antecedent, Rule};
//! use fuzzy_inference_engine::variable::{LinguisticVariable, Term};
//!
//! let temperature = LinguisticVariable::new("temperature", 0.0, 40.0)?
//!     .with_term(Term::new("cold", Triangular::new(0.0, 0.0, 20.0)?))
//!     .with_term(Term::new("hot", Triangular::new(20.0, 40.0, 40.0)?));
//!
//! let speed = LinguisticVariable::new("speed", 0.0, 100.0)?
//!     .with_term(Term::new("slow", Triangular::new(0.0, 0.0, 50.0)?))
//!     .with_term(Term::new("fast", Triangular::new(50.0, 100.0, 100.0)?));
//!
//! let fan = Mamdani::new(speed)
//!     .with_input(temperature)
//!     .with_rule(Rule::new(Antecedent::is("temperature", "cold"), "speed", "slow"))
//!     .with_rule(Rule::new(Antecedent::is("temperature", "hot"), "speed", "fast"));
//!
//! let values = HashMap::from([("temperature".to_string(), 30.0)]);
//! let speed = fan.evaluate(&values)?;
//! assert!(speed > 50.0);
//! # Ok::<(), fuzzy_inference_engine::Error>(())
//! ```
//!
//! A complete system with two inputs, the classic tipping problem, is in
//! `examples/tipping.rs`. Run it with `cargo run --example tipping`.
#![forbid(unsafe_code)]
#![deny(missing_docs)]

mod error;
pub mod mamdani;
pub mod membership;
pub mod operators;
pub mod rule;
pub mod variable;
pub use error::Error;
