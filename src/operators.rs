//! Fuzzy logic operators defined by Zadeh.

/// Returns the fuzzy AND of two degrees, defined by Zadeh as their minimum.
pub fn and(a: f64, b: f64) -> f64 {
    a.min(b)
}

/// Returns the fuzzy OR of two degrees, defined by Zadeh as their maximum.
pub fn or(a: f64, b: f64) -> f64 {
    a.max(b)
}

/// Returns the fuzzy NOT of a degree, defined by Zadeh as its complement `1 - a`.
pub fn not(a: f64) -> f64 {
    1.0 - a
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zadeh_operators_match_the_tipping_example() {
        assert_eq!(and(0.7, 0.3), 0.3);
        assert_eq!(or(0.3, 0.7), 0.7);
        assert!((not(0.7) - 0.3).abs() < 1e-12);
    }
}
