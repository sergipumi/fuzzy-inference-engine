//! Linguistic variables and their terms.

use crate::Error;
use crate::membership::MembershipFunction;

/// A named term of a linguistic variable, such as "cold", with its membership function.
#[derive(Debug)]
pub struct Term {
    name: String,
    function: Box<dyn MembershipFunction>,
}

impl Term {
    /// Creates a term with the given name and membership function.
    pub fn new(name: &str, function: impl MembershipFunction + 'static) -> Self {
        Self {
            name: name.to_string(),
            function: Box::new(function),
        }
    }

    /// Returns the name of the term.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Returns the degree of membership of `x` in this term.
    pub fn membership(&self, x: f64) -> f64 {
        self.function.membership(x)
    }
}

/// A linguistic variable, such as "temperature", with its universe and its terms.
#[derive(Debug)]
pub struct LinguisticVariable {
    name: String,
    min: f64,
    max: f64,
    terms: Vec<Term>,
}

impl LinguisticVariable {
    /// Creates a linguistic variable with no terms over the universe `[min, max]`.
    ///
    /// # Errors
    ///
    /// Returns [`Error::InvalidUniverse`] if `min` or `max` is not finite,
    /// or if `min < max` does not hold.
    pub fn new(name: &str, min: f64, max: f64) -> Result<Self, Error> {
        if !(min.is_finite() && max.is_finite() && min < max) {
            return Err(Error::InvalidUniverse);
        }
        Ok(Self {
            name: name.to_string(),
            min,
            max,
            terms: Vec::new(),
        })
    }

    /// Adds a term to the variable and returns the variable.
    pub fn with_term(mut self, term: Term) -> Self {
        self.terms.push(term);
        self
    }

    /// Returns the name of the variable.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Returns the universe of discourse as `(min, max)`.
    pub fn universe(&self) -> (f64, f64) {
        (self.min, self.max)
    }

    /// Returns the degree of membership of `x` in each term, in the order the terms were added.
    pub fn fuzzify(&self, x: f64) -> Vec<(&str, f64)> {
        self.terms
            .iter()
            .map(|term| (term.name(), term.membership(x)))
            .collect()
    }

    /// Returns the term with the given name, if the variable has one.
    pub fn term(&self, name: &str) -> Option<&Term> {
        self.terms.iter().find(|term| term.name() == name)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::membership::{Trapezoidal, Triangular};

    #[test]
    fn term_keeps_its_name_and_function() {
        let term = Term::new("warm", Triangular::new(15.0, 22.0, 30.0).unwrap());
        assert_eq!(term.name(), "warm");
        assert_eq!(term.membership(22.0), 1.0);
    }

    #[test]
    fn variable_fuzzifies_into_each_term() {
        let temperature = LinguisticVariable::new("temperature", 0.0, 40.0)
            .unwrap()
            .with_term(Term::new(
                "cold",
                Trapezoidal::new(0.0, 0.0, 10.0, 18.0).unwrap(),
            ))
            .with_term(Term::new(
                "warm",
                Trapezoidal::new(15.0, 20.0, 25.0, 30.0).unwrap(),
            ))
            .with_term(Term::new(
                "hot",
                Trapezoidal::new(26.0, 34.0, 40.0, 40.0).unwrap(),
            ));

        assert_eq!(
            temperature.fuzzify(17.0),
            vec![("cold", 0.125), ("warm", 0.4), ("hot", 0.0)]
        );
    }

    #[test]
    fn variable_rejects_invalid_universe() {
        assert_eq!(
            LinguisticVariable::new("temperature", 40.0, 0.0).unwrap_err(),
            Error::InvalidUniverse
        );
        assert_eq!(
            LinguisticVariable::new("temperature", 0.0, f64::INFINITY).unwrap_err(),
            Error::InvalidUniverse
        );
    }
}
