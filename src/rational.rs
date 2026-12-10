//! Exact fractions: [`Rational`], a ratio of two `i64` kept in lowest terms.
//!
//! The rest of the crate rounds (every function is an IEEE 754 operation sequence); this module does
//! not. A value is `numer / denom` with `denom > 0` and `gcd(|numer|, denom) = 1`, so two equal values
//! have the same two integers and `==` is equality of the numbers. Every operation is computed in
//! `i128` (a product of two `i64` fits) and reduced; a result whose reduced form does not fit in `i64`
//! is `None`, never a wrapped or rounded value. Nothing here panics, and nothing here is a float: the
//! module is integer arithmetic only, so it has no function pin.

use core::cmp::Ordering;

/// A fraction `numer / denom` in lowest terms with `denom > 0`; zero is `0 / 1`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Rational {
    numer: i64,
    denom: i64,
}

fn gcd_u128(mut a: u128, mut b: u128) -> u128 {
    while b != 0 {
        let r = a % b;
        a = b;
        b = r;
    }
    a
}

/// Reduce `n / d` (`d != 0`) to lowest terms with a positive denominator; `None` if the result does
/// not fit in `i64`.
fn reduce(n: i128, d: i128) -> Option<Rational> {
    if d == 0 {
        return None;
    }
    if n == 0 {
        return Some(Rational::ZERO);
    }
    let g = gcd_u128(n.unsigned_abs(), d.unsigned_abs());
    // g divides both, and g >= 1; the quotients' magnitudes are at most the operands'.
    let g = i128::try_from(g).ok()?;
    let (mut n, mut d) = (n / g, d / g);
    if d < 0 {
        n = n.checked_neg()?;
        d = d.checked_neg()?;
    }
    Some(Rational {
        numer: i64::try_from(n).ok()?,
        denom: i64::try_from(d).ok()?,
    })
}

impl Rational {
    /// `0 / 1`.
    pub const ZERO: Self = Self { numer: 0, denom: 1 };
    /// `1 / 1`.
    pub const ONE: Self = Self { numer: 1, denom: 1 };

    /// The integer `n` as `n / 1`.
    #[must_use]
    pub const fn integer(n: i64) -> Self {
        Self { numer: n, denom: 1 }
    }

    /// `numer / denom` in lowest terms; `None` when `denom == 0`, or when the reduced value does not
    /// fit (`i64::MIN / -1`).
    #[must_use]
    pub fn new(numer: i64, denom: i64) -> Option<Self> {
        reduce(i128::from(numer), i128::from(denom))
    }

    /// The numerator in lowest terms (carries the sign).
    #[must_use]
    pub const fn numer(self) -> i64 {
        self.numer
    }

    /// The denominator in lowest terms (always `> 0`).
    #[must_use]
    pub const fn denom(self) -> i64 {
        self.denom
    }

    /// `self + rhs`, or `None` if the reduced sum does not fit.
    #[must_use]
    pub fn checked_add(self, rhs: Self) -> Option<Self> {
        let (a, b) = (i128::from(self.numer), i128::from(self.denom));
        let (c, d) = (i128::from(rhs.numer), i128::from(rhs.denom));
        reduce(
            a.checked_mul(d)?.checked_add(c.checked_mul(b)?)?,
            b.checked_mul(d)?,
        )
    }

    /// `self - rhs`, or `None` if the reduced difference does not fit.
    #[must_use]
    pub fn checked_sub(self, rhs: Self) -> Option<Self> {
        let (a, b) = (i128::from(self.numer), i128::from(self.denom));
        let (c, d) = (i128::from(rhs.numer), i128::from(rhs.denom));
        reduce(
            a.checked_mul(d)?.checked_sub(c.checked_mul(b)?)?,
            b.checked_mul(d)?,
        )
    }

    /// `self × rhs`, or `None` if the reduced product does not fit.
    #[must_use]
    pub fn checked_mul(self, rhs: Self) -> Option<Self> {
        let n = i128::from(self.numer).checked_mul(i128::from(rhs.numer))?;
        let d = i128::from(self.denom).checked_mul(i128::from(rhs.denom))?;
        reduce(n, d)
    }

    /// `self ÷ rhs`, or `None` when `rhs` is zero or the reduced quotient does not fit.
    #[must_use]
    pub fn checked_div(self, rhs: Self) -> Option<Self> {
        let n = i128::from(self.numer).checked_mul(i128::from(rhs.denom))?;
        let d = i128::from(self.denom).checked_mul(i128::from(rhs.numer))?;
        reduce(n, d)
    }

    /// `-self`, or `None` for `i64::MIN / d`.
    #[must_use]
    pub fn checked_neg(self) -> Option<Self> {
        Some(Self {
            numer: self.numer.checked_neg()?,
            denom: self.denom,
        })
    }

    /// `1 / self`, or `None` for zero (and for `i64::MIN / d`, whose reciprocal's denominator does
    /// not fit).
    #[must_use]
    pub fn recip(self) -> Option<Self> {
        reduce(i128::from(self.denom), i128::from(self.numer))
    }

    /// The largest integer `<= self`.
    #[must_use]
    pub const fn floor(self) -> i64 {
        self.numer.div_euclid(self.denom)
    }

    /// `self - floor(self)`, in `[0, 1)`.
    #[must_use]
    pub const fn fract(self) -> Self {
        Self {
            numer: self.numer.rem_euclid(self.denom),
            denom: self.denom,
        }
    }

    /// The mixed-number parts `(floor(self), fract(self))`: `7/3` is `(2, 1/3)`, `-7/3` is
    /// `(-3, 2/3)`.
    #[must_use]
    pub const fn mixed(self) -> (i64, Self) {
        (self.floor(), self.fract())
    }
}

impl PartialOrd for Rational {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Rational {
    /// `a/b <=> c/d` as `a·d <=> c·b` in `i128` (both denominators positive; each product fits).
    fn cmp(&self, other: &Self) -> Ordering {
        let l = i128::from(self.numer) * i128::from(other.denom);
        let r = i128::from(other.numer) * i128::from(self.denom);
        l.cmp(&r)
    }
}
