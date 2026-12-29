/// A fraction that is not negative.
#[derive(Clone, Copy)]
pub(crate) struct Fraction {
    numerator: u128,
    denominator: u128,
}

impl Fraction {
    /// The denominator cannot be 0.
    pub(crate) const fn new(numerator: u128, denominator: u128) -> Self {
        Self {
            numerator,
            denominator,
        }
    }

    /// Multiplying across could need 256 bits. Instead, it compares the whole parts, and then
    /// what is left of both upside down, as in Euclid's algorithm.
    pub(crate) const fn is_less_than(self, other: Self) -> bool {
        let (mut a, mut b) = (self, other);
        loop {
            let (whole_a, whole_b) = (a.numerator / a.denominator, b.numerator / b.denominator);
            let (rest_a, rest_b) = (a.numerator % a.denominator, b.numerator % b.denominator);
            if whole_a != whole_b {
                return whole_a < whole_b;
            }
            if rest_a == 0 || rest_b == 0 {
                return rest_a < rest_b;
            }
            (a, b) = (
                Self::new(b.denominator, rest_b),
                Self::new(a.denominator, rest_a),
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Fraction;

    #[test]
    fn compares() {
        for (a, b, c, d) in (0..4096_u128).map(|i| (i % 8, i / 8 % 8, i / 64 % 8, i / 512)) {
            let less = Fraction::new(a, b + 1).is_less_than(Fraction::new(c, d + 1));
            assert_eq!(
                less,
                a * (d + 1) < c * (b + 1),
                "{a}/{} < {c}/{}",
                b + 1,
                d + 1
            );
        }
    }

    #[test]
    fn compares_the_largest() {
        let (max, half) = (u128::MAX, u128::MAX / 2);
        let nearly_one = Fraction::new(max - 1, max);
        assert!(Fraction::new(max - 2, max - 1).is_less_than(nearly_one));
        assert!(!nearly_one.is_less_than(Fraction::new(max - 2, max - 1)));
        assert!(!nearly_one.is_less_than(nearly_one));
        assert!(Fraction::new(half, max).is_less_than(Fraction::new(1, 2)));
    }
}
