//! Mamdani fuzzy inference with centroid defuzzification.

use std::collections::HashMap;

use crate::Error;
use crate::operators;
use crate::rule::{Degrees, Rule};
use crate::variable::LinguisticVariable;

/// A Mamdani fuzzy inference system with one output variable.
#[derive(Debug)]
pub struct Mamdani {
    inputs: Vec<LinguisticVariable>,
    output: LinguisticVariable,
    rules: Vec<Rule>,
    resolution: usize,
}

impl Mamdani {
    /// The default number of points used to discretize the output universe.
    pub const DEFAULT_RESOLUTION: usize = 1001;

    /// Creates a system with the given output variable, no inputs and no rules.
    pub fn new(output: LinguisticVariable) -> Self {
        Self {
            inputs: Vec::new(),
            output,
            rules: Vec::new(),
            resolution: Self::DEFAULT_RESOLUTION,
        }
    }

    /// Adds an input to the variable and returns the system.
    pub fn with_input(mut self, input: LinguisticVariable) -> Self {
        self.inputs.push(input);
        self
    }

    /// Adds a rule to the variable and returns the system.
    pub fn with_rule(mut self, rule: Rule) -> Self {
        self.rules.push(rule);
        self
    }

    /// Evaluates the system for the given input values and returns the crisp output.
    ///
    /// # Errors
    ///
    /// Returns [`Error::MissingInput`] if an input variable has no value,
    /// [`Error::UnknownTerm`] if a rule refers to a term that does not exist,
    /// and [`Error::NoRuleFired`] if every rule has a firing strength of zero.
    pub fn evaluate(&self, values: &HashMap<String, f64>) -> Result<f64, Error> {
        // Steps 1 and 2: fuzzify the inputs.
        let degrees = self.fuzzify(values)?;

        // Step 3: the firing strength of each rule, with its output term.
        let mut clipped = Vec::new();
        for rule in &self.rules {
            let strength = rule.strength(&degrees)?;
            let term = self
                .output
                .term(rule.output_term())
                .ok_or_else(|| Error::UnknownTerm {
                    variable: self.output.name().to_string(),
                    term: rule.output_term().to_string(),
                })?;
            clipped.push((term, strength));
        }

        // Steps 4 to 6: clip, aggregate and take the centroid over a grid of points.
        let (min, max) = self.output.universe();
        let step = (max - min) / (self.resolution - 1) as f64;
        let mut weighted_sum = 0.0;
        let mut area = 0.0;
        for i in 0..self.resolution {
            let x = min + step * i as f64;
            let mu = clipped
                .iter()
                .map(|(term, strength)| operators::and(term.membership(x), *strength))
                .fold(0.0, operators::or);
            weighted_sum += x * mu;
            area += mu;
        }
        if area == 0.0 {
            return Err(Error::NoRuleFired);
        }
        Ok(weighted_sum / area)
    }

    fn fuzzify(&self, values: &HashMap<String, f64>) -> Result<Degrees, Error> {
        let mut degrees = Degrees::new();
        for input in &self.inputs {
            let value = values
                .get(input.name())
                .ok_or_else(|| Error::MissingInput {
                    variable: input.name().to_string(),
                })?;
            let terms = input
                .fuzzify(*value)
                .into_iter()
                .map(|(name, degree)| (name.to_string(), degree))
                .collect();
            degrees.insert(input.name().to_string(), terms);
        }
        Ok(degrees)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::membership::Triangular;
    use crate::rule::Antecedent;
    use crate::variable::Term;

    fn tri(a: f64, b: f64, c: f64) -> Triangular {
        Triangular::new(a, b, c).unwrap()
    }

    fn tipping_system() -> Mamdani {
        let service = LinguisticVariable::new("service", 0.0, 10.0)
            .unwrap()
            .with_term(Term::new("poor", tri(0.0, 0.0, 5.0)))
            .with_term(Term::new("normal", tri(0.0, 5.0, 10.0)))
            .with_term(Term::new("excellent", tri(5.0, 10.0, 10.0)));
        let food = LinguisticVariable::new("food", 0.0, 10.0)
            .unwrap()
            .with_term(Term::new("bad", tri(0.0, 0.0, 10.0)))
            .with_term(Term::new("good", tri(0.0, 10.0, 10.0)));
        let tip = LinguisticVariable::new("tip", 0.0, 30.0)
            .unwrap()
            .with_term(Term::new("low", tri(0.0, 0.0, 15.0)))
            .with_term(Term::new("medium", tri(5.0, 15.0, 25.0)))
            .with_term(Term::new("high", tri(15.0, 30.0, 30.0)));
        Mamdani::new(tip)
            .with_input(service)
            .with_input(food)
            .with_rule(Rule::new(
                Antecedent::is("service", "poor").or(Antecedent::is("food", "bad")),
                "tip",
                "low",
            ))
            .with_rule(Rule::new(
                Antecedent::is("service", "normal"),
                "tip",
                "medium",
            ))
            .with_rule(Rule::new(
                Antecedent::is("service", "excellent").and(Antecedent::is("food", "good")),
                "tip",
                "high",
            ))
    }

    #[test]
    fn tipping_example_gives_the_expected_tip() {
        let values = HashMap::from([("service".to_string(), 7.0), ("food".to_string(), 8.0)]);
        let tip = tipping_system().evaluate(&values).unwrap();
        assert!((tip - 16.42).abs() < 0.01, "tip was {tip}");
    }

    #[test]
    fn missing_input_is_an_error() {
        let values = HashMap::from([("service".to_string(), 7.0)]);
        assert_eq!(
            tipping_system().evaluate(&values),
            Err(Error::MissingInput {
                variable: "food".to_string()
            })
        );
    }
}
