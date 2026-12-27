//! Membership functions that map a crisp value to a degree of membership in [0, 1].

use crate::Error;

/// A function that maps a crisp value to a degree of membership in `[0, 1]`.
pub trait MembershipFunction: std::fmt::Debug {
    /// Returns the degree of membership of `x`, a value in `[0, 1]`.
    fn membership(&self, x: f64) -> f64;
}

/// A triangular membership function defined by three points `a <= b <= c`.
///
/// The degree of membership is 0 outside `[a, c]`, rises linearly
/// from `a` to the peak at `b` (where it is 1), and falls linearly to `c`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Triangular {
    a: f64,
    b: f64,
    c: f64,
}

impl Triangular {
    /// Creates a triangular membership function with vertices `a`, `b` and `c`.
    ///
    /// # Errors
    ///
    /// Returns [`Error::NonFiniteParameter`] if any parameter is NaN or infinite,
    /// and [`Error::UnorderedParameters`] if `a <= b <= c` does not hold.
    pub fn new(a: f64, b: f64, c: f64) -> Result<Self, Error> {
        if !(a.is_finite() && b.is_finite() && c.is_finite()) {
            return Err(Error::NonFiniteParameter);
        }
        if !(a <= b && b <= c) {
            return Err(Error::UnorderedParameters);
        }
        Ok(Self { a, b, c })
    }
}

impl MembershipFunction for Triangular {
    fn membership(&self, x: f64) -> f64 {
        if x < self.a || x > self.c {
            0.0
        } else if x == self.b {
            1.0
        } else if x < self.b {
            (x - self.a) / (self.b - self.a)
        } else {
            (self.c - x) / (self.c - self.b)
        }
    }
}

/// A trapezoidal membership function defined by four points `a <= b <= c <= d`.
///
/// The degree of membership is 1 on the plateau `[b, c]`, rises linearly
/// from `a` to `b`, falls linearly from `c` to `d`, and is 0 outside `[a, d]`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Trapezoidal {
    a: f64,
    b: f64,
    c: f64,
    d: f64,
}

impl Trapezoidal {
    /// Creates a trapezoidal membership function with vertices `a`, `b`, `c` and `d`.
    ///
    /// # Errors
    ///
    /// Returns [`Error::NonFiniteParameter`] if any parameter is NaN or infinite,
    /// and [`Error::UnorderedParameters`] if `a <= b <= c <= d` does not hold.
    pub fn new(a: f64, b: f64, c: f64, d: f64) -> Result<Self, Error> {
        if !(a.is_finite() && b.is_finite() && c.is_finite() && d.is_finite()) {
            return Err(Error::NonFiniteParameter);
        }
        if !(a <= b && b <= c && c <= d) {
            return Err(Error::UnorderedParameters);
        }
        Ok(Self { a, b, c, d })
    }
}

impl MembershipFunction for Trapezoidal {
    fn membership(&self, x: f64) -> f64 {
        if x < self.a || x > self.d {
            0.0
        } else if x >= self.b && x <= self.c {
            1.0
        } else if x < self.b {
            (x - self.a) / (self.b - self.a)
        } else {
            (self.d - x) / (self.d - self.c)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn triangular_is_one_at_peak() {
        let t = Triangular::new(15.0, 22.0, 30.0).unwrap();
        assert_eq!(t.membership(22.0), 1.0);
    }

    #[test]
    fn triangular_is_zero_outside_support() {
        let t = Triangular::new(15.0, 22.0, 30.0).unwrap();
        assert_eq!(t.membership(10.0), 0.0);
        assert_eq!(t.membership(30.0), 0.0);
    }

    #[test]
    fn triangular_rising_and_falling_edges() {
        let t = Triangular::new(15.0, 22.0, 30.0).unwrap();
        assert!((t.membership(18.0) - 3.0 / 7.0).abs() < 1e-12);
        assert_eq!(t.membership(26.0), 0.5);
    }

    #[test]
    fn triangular_with_vertical_left_side() {
        let t = Triangular::new(0.0, 0.0, 5.0).unwrap();
        assert_eq!(t.membership(0.0), 1.0);
    }

    #[test]
    fn triangular_with_vertical_right_side() {
        let t = Triangular::new(26.0, 40.0, 40.0).unwrap();
        assert_eq!(t.membership(40.0), 1.0);
    }

    #[test]
    fn triangular_rejects_unordered_parameters() {
        assert_eq!(
            Triangular::new(30.0, 22.0, 15.0),
            Err(Error::UnorderedParameters)
        );
    }

    #[test]
    fn triangular_rejects_non_finite_parameters() {
        assert_eq!(
            Triangular::new(f64::NAN, 22.0, 30.0),
            Err(Error::NonFiniteParameter)
        );
        assert_eq!(
            Triangular::new(15.0, f64::INFINITY, 30.0),
            Err(Error::NonFiniteParameter)
        );
    }

    #[test]
    fn trapezoidal_is_one_on_plateau() {
        let t = Trapezoidal::new(15.0, 20.0, 25.0, 30.0).unwrap();
        assert_eq!(t.membership(20.0), 1.0);
        assert_eq!(t.membership(22.0), 1.0);
        assert_eq!(t.membership(25.0), 1.0);
    }

    #[test]
    fn trapezoidal_is_zero_outside_support() {
        let t = Trapezoidal::new(15.0, 20.0, 25.0, 30.0).unwrap();
        assert_eq!(t.membership(10.0), 0.0);
        assert_eq!(t.membership(15.0), 0.0);
        assert_eq!(t.membership(30.0), 0.0);
        assert_eq!(t.membership(35.0), 0.0);
    }

    #[test]
    fn trapezoidal_rising_and_falling_edges() {
        let t = Trapezoidal::new(15.0, 20.0, 25.0, 30.0).unwrap();
        assert_eq!(t.membership(17.5), 0.5);
        assert!((t.membership(27.0) - 0.6).abs() < 1e-12);
    }

    #[test]
    fn trapezoidal_with_vertical_left_side() {
        let t = Trapezoidal::new(0.0, 0.0, 10.0, 18.0).unwrap();
        assert_eq!(t.membership(0.0), 1.0);
    }

    #[test]
    fn trapezoidal_with_vertical_right_side() {
        let t = Trapezoidal::new(26.0, 34.0, 40.0, 40.0).unwrap();
        assert_eq!(t.membership(40.0), 1.0);
    }

    #[test]
    fn trapezoidal_rejects_unordered_parameters() {
        assert_eq!(
            Trapezoidal::new(15.0, 25.0, 20.0, 30.0),
            Err(Error::UnorderedParameters)
        );
    }

    #[test]
    fn trapezoidal_rejects_non_finite_parameters() {
        assert_eq!(
            Trapezoidal::new(f64::NAN, 20.0, 25.0, 30.0),
            Err(Error::NonFiniteParameter)
        );
        assert_eq!(
            Trapezoidal::new(15.0, 20.0, 25.0, f64::NEG_INFINITY),
            Err(Error::NonFiniteParameter)
        );
    }

    #[test]
    fn membership_functions_share_a_common_trait() {
        let terms: Vec<Box<dyn MembershipFunction>> = vec![
            Box::new(Trapezoidal::new(0.0, 0.0, 10.0, 18.0).unwrap()),
            Box::new(Triangular::new(15.0, 22.0, 30.0).unwrap()),
        ];
        let degrees: Vec<f64> = terms.iter().map(|t| t.membership(22.0)).collect();
        assert_eq!(degrees, vec![0.0, 1.0]);
    }
}
