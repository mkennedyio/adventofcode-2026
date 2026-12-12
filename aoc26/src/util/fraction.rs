//! Exact fractions, so midpoints and elimination never lose precision.

use std::ops::{Add, Div, Mul, Sub};

/// A fraction in lowest terms with a positive denominator.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Frac {
    pub n: i128,
    pub d: i128,
}

fn gcd(a: i128, b: i128) -> i128 {
    if b == 0 { a.abs() } else { gcd(b, a % b) }
}

impl Frac {
    pub const ZERO: Frac = Frac { n: 0, d: 1 };
    pub const ONE: Frac = Frac { n: 1, d: 1 };

    pub fn int(n: i64) -> Frac {
        Frac { n: n as i128, d: 1 }
    }

    pub fn new(n: i128, d: i128) -> Frac {
        let g = gcd(n, d).max(1);
        let s = if d < 0 { -1 } else { 1 };
        Frac { n: s * n / g, d: s * d / g }
    }

    pub fn is_zero(self) -> bool {
        self.n == 0
    }
}

// Overflow would silently corrupt an answer, so these panic instead.
impl Add for Frac {
    type Output = Frac;
    fn add(self, o: Frac) -> Frac {
        let n = (self.n.checked_mul(o.d))
            .and_then(|a| o.n.checked_mul(self.d).and_then(|b| a.checked_add(b)));
        Frac::new(n.expect("fraction overflow"), self.d.checked_mul(o.d).expect("fraction overflow"))
    }
}

impl Sub for Frac {
    type Output = Frac;
    fn sub(self, o: Frac) -> Frac {
        self + Frac { n: -o.n, d: o.d }
    }
}

impl Mul for Frac {
    type Output = Frac;
    fn mul(self, o: Frac) -> Frac {
        Frac::new(
            self.n.checked_mul(o.n).expect("fraction overflow"),
            self.d.checked_mul(o.d).expect("fraction overflow"),
        )
    }
}

impl Div for Frac {
    type Output = Frac;
    fn div(self, o: Frac) -> Frac {
        self * Frac::new(o.d, o.n)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arithmetic_stays_in_lowest_terms() {
        let half = Frac::new(1, 2);
        let third = Frac::new(1, 3);
        assert_eq!(half + third, Frac::new(5, 6));
        assert_eq!(half - third, Frac::new(1, 6));
        assert_eq!(half * third, Frac::new(1, 6));
        assert_eq!(half / third, Frac::new(3, 2));
        assert_eq!(Frac::new(2, -4), Frac::new(-1, 2));
        assert!((half - half).is_zero());
    }
}
