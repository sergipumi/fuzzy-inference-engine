//! The classic tipping problem: how much to tip, given the service and the food.
//!
//! Run it with `cargo run --example tipping`.

use std::collections::HashMap;

use fuzzy_inference_engine::Error;
use fuzzy_inference_engine::mamdani::Mamdani;
use fuzzy_inference_engine::membership::Triangular;
use fuzzy_inference_engine::rule::{Antecedent, Rule};
use fuzzy_inference_engine::variable::{LinguisticVariable, Term};

fn main() -> Result<(), Error> {
    // Step 0: the variables, their terms and the rules, as an expert would define them.
    let service = LinguisticVariable::new("service", 0.0, 10.0)?
        .with_term(Term::new("poor", Triangular::new(0.0, 0.0, 5.0)?))
        .with_term(Term::new("normal", Triangular::new(0.0, 5.0, 10.0)?))
        .with_term(Term::new("excellent", Triangular::new(5.0, 10.0, 10.0)?));

    let food = LinguisticVariable::new("food", 0.0, 10.0)?
        .with_term(Term::new("bad", Triangular::new(0.0, 0.0, 10.0)?))
        .with_term(Term::new("good", Triangular::new(0.0, 10.0, 10.0)?));

    let tip = LinguisticVariable::new("tip", 0.0, 30.0)?
        .with_term(Term::new("low", Triangular::new(0.0, 0.0, 15.0)?))
        .with_term(Term::new("medium", Triangular::new(5.0, 15.0, 25.0)?))
        .with_term(Term::new("high", Triangular::new(15.0, 30.0, 30.0)?));

    let system = Mamdani::new(tip)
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
        ));

    // Steps 1 to 6: give the inputs and get the crisp output.
    for (service, food) in [(7.0, 8.0), (3.0, 4.0), (10.0, 10.0)] {
        let values = HashMap::from([("service".to_string(), service), ("food".to_string(), food)]);
        let tip = system.evaluate(&values)?;
        println!("service {service:>4}, food {food:>4} -> tip {tip:.1} %");
    }

    Ok(())
}
