# fuzzy-inference-engine

[![Crates.io](https://img.shields.io/crates/v/fuzzy-inference-engine.svg)](https://crates.io/crates/fuzzy-inference-engine)
[![Documentation](https://docs.rs/fuzzy-inference-engine/badge.svg)](https://docs.rs/fuzzy-inference-engine)

A fuzzy inference engine for Rust with Mamdani systems.

Fuzzy logic describes values with words, such as "cold" or "hot", and lets a value belong to each word to a degree between 0 and 1. A fuzzy inference system turns crisp inputs into a crisp output by applying IF-THEN rules written with those words.

## Features

- Triangular and trapezoidal membership functions, behind a `MembershipFunction` trait you can implement for your own shapes.
- Linguistic variables with named terms.
- IF-THEN rules combined with Zadeh operators: AND is the minimum, OR is the maximum and NOT is `1 - x`.
- Mamdani inference with centroid defuzzification.
- No `unsafe` code, no dependencies, and every public item documented.

## Installation

```sh
cargo add fuzzy-inference-engine
```

## Example: the tipping problem

How much to tip, given the quality of the service and the food, each from 0 to 10:

```rust
use std::collections::HashMap;

use fuzzy_inference_engine::mamdani::Mamdani;
use fuzzy_inference_engine::membership::Triangular;
use fuzzy_inference_engine::rule::{Antecedent, Rule};
use fuzzy_inference_engine::variable::{LinguisticVariable, Term};

fn main() -> Result<(), fuzzy_inference_engine::Error> {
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
        .with_rule(Rule::new(Antecedent::is("service", "normal"), "tip", "medium"))
        .with_rule(Rule::new(
            Antecedent::is("service", "excellent").and(Antecedent::is("food", "good")),
            "tip",
            "high",
        ));

    let values = HashMap::from([("service".to_string(), 7.0), ("food".to_string(), 8.0)]);
    let tip = system.evaluate(&values)?;
    println!("tip: {tip:.1} %"); // tip: 16.4 %
    Ok(())
}
```

Run it from a clone of this repository with `cargo run --example tipping`.

## Status

Version 0.1.0 is an early release with a small, tested core. Planned next: 

- More membership functions, such as Gaussian and sigmoid.
- Interchangeable operator families, such as product and Łukasiewicz.
- More defuzzification methods.
- Takagi-Sugeno inference.
- An interactive web demo compiled to WebAssembly.

Feedback, issues and pull requests are welcome.

## License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE) or <https://www.apache.org/licenses/LICENSE-2.0>)
- MIT license ([LICENSE-MIT](LICENSE-MIT) or <https://opensource.org/licenses/MIT>)

at your option.

### Contributing

Contributions are welcome! Feel free to open an issue or a pull request, whether it is a bug fix, an improvement to the code or the documentation, or one of the planned features listed above. For larger changes, please open an issue first.

By contributing, you agree that your contributions will be licensed under the same terms as the project: MIT OR Apache-2.0.