//! Fuzzy IF-THEN rules and their firing strength.

use std::collections::HashMap;

use crate::Error;
use crate::operators;

/// The degree of each term of each variable: `degrees["service"]["good"]`.
pub type Degrees = HashMap<String, HashMap<String, f64>>;

/// A condition in the IF part of a rule, such as "service IS good AND food IS good".
#[derive(Debug, Clone, PartialEq)]
pub enum Antecedent {
    /// The variable takes the term, such as "service IS good".
    Is {
        /// The name of the variable.
        variable: String,
        /// The name of the term.
        term: String,
    },
    /// Both conditions hold.
    And(Box<Antecedent>, Box<Antecedent>),
    /// At least one condition holds.
    Or(Box<Antecedent>, Box<Antecedent>),
    /// The condition does not hold.
    Not(Box<Antecedent>),
}

impl Antecedent {
    /// Creates the condition "`variable` IS `term`".
    pub fn is(variable: &str, term: &str) -> Self {
        Self::Is {
            variable: variable.to_string(),
            term: term.to_string(),
        }
    }

    /// Combines this condition and `other` with AND.
    pub fn and(self, other: Antecedent) -> Self {
        Self::And(Box::new(self), Box::new(other))
    }

    /// Combines this condition and `other` with OR.
    pub fn or(self, other: Antecedent) -> Self {
        Self::Or(Box::new(self), Box::new(other))
    }

    /// Negates this condition.
    pub fn negate(self) -> Self {
        Self::Not(Box::new(self))
    }

    /// Returns the degree to which this condition holds, using Zadeh operators.
    ///
    /// # Errors
    ///
    /// Returns [`Error::UnknownTerm`] if a variable or term has no entry in `degrees`.
    pub fn strength(&self, degrees: &Degrees) -> Result<f64, Error> {
        match self {
            Self::Is { variable, term } => degrees
                .get(variable)
                .and_then(|terms| terms.get(term))
                .copied()
                .ok_or_else(|| Error::UnknownTerm {
                    variable: variable.clone(),
                    term: term.clone(),
                }),
            Self::And(a, b) => Ok(operators::and(a.strength(degrees)?, b.strength(degrees)?)),
            Self::Or(a, b) => Ok(operators::or(a.strength(degrees)?, b.strength(degrees)?)),
            Self::Not(a) => Ok(operators::not(a.strength(degrees)?)),
        }
    }
}

/// A fuzzy rule: IF the antecedent holds THEN the output variable takes the output term.
#[derive(Debug, Clone, PartialEq)]
pub struct Rule {
    antecedent: Antecedent,
    output_variable: String,
    output_term: String,
}

impl Rule {
    /// Creates a complete Rule (Antecedent + Consequent).
    ///
    /// Creates a rule from its antecedent and its consequent, "`output_variable` IS `output_term`".
    pub fn new(antecedent: Antecedent, output_variable: &str, output_term: &str) -> Self {
        Self {
            antecedent,
            output_variable: output_variable.to_string(),
            output_term: output_term.to_string(),
        }
    }
    /// Returns the name of the output variable.
    pub fn output_variable(&self) -> &str {
        &self.output_variable
    }
    /// Returns the name of the output variable.
    pub fn output_term(&self) -> &str {
        &self.output_term
    }
    /// Returns the name of the output variable.
    pub fn antecedent(&self) -> &Antecedent {
        &self.antecedent
    }
    /// Returns the firing strength of the rule: the degree to which its antecedent holds.
    ///
    /// # Errors
    ///
    /// Returns [`Error::UnknownTerm`] if the antecedent refers to a variable or term
    /// that has no entry in `degrees`.
    pub fn strength(&self, degrees: &Degrees) -> Result<f64, Error> {
        self.antecedent.strength(degrees)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tipping_degrees() -> Degrees {
        let mut degrees = Degrees::new();
        degrees.insert(
            "service".to_string(),
            HashMap::from([("poor".to_string(), 0.3), ("good".to_string(), 0.7)]),
        );
        degrees.insert(
            "food".to_string(),
            HashMap::from([("bad".to_string(), 0.7), ("good".to_string(), 0.3)]),
        );
        degrees
    }

    #[test]
    fn antecedent_strength_matches_the_tipping_example() {
        let degrees = tipping_degrees();
        let r1 = Antecedent::is("service", "poor").or(Antecedent::is("food", "bad"));
        let r2 = Antecedent::is("service", "good").and(Antecedent::is("food", "good"));
        assert_eq!(r1.strength(&degrees), Ok(0.7));
        assert_eq!(r2.strength(&degrees), Ok(0.3));
    }

    #[test]
    fn negated_antecedent_uses_the_complement() {
        let degrees = tipping_degrees();
        let strength = Antecedent::is("service", "good")
            .negate()
            .strength(&degrees)
            .unwrap();
        assert!((strength - 0.3).abs() < 1e-12);
    }

    #[test]
    fn unknown_term_is_an_error() {
        let degrees = tipping_degrees();
        assert_eq!(
            Antecedent::is("service", "excellent").strength(&degrees),
            Err(Error::UnknownTerm {
                variable: "service".to_string(),
                term: "excellent".to_string(),
            })
        );
    }

    #[test]
    fn rule_strength_comes_from_its_antecedent() {
        let degrees = tipping_degrees();
        let rule = Rule::new(
            Antecedent::is("service", "good").and(Antecedent::is("food", "good")),
            "tip",
            "high",
        );
        assert_eq!(rule.strength(&degrees), Ok(0.3));
        assert_eq!(rule.output_term(), "high");
    }
}
