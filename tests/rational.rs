//! `Rational` against closed forms and published values, never against its own output.
//!
//! Oracles: the telescoping sum Σ_{k=1}^{n} 1/(k(k+1)) = n/(n+1); the geometric sum
//! Σ_{k=0}^{n} 2^-k = 2 - 2^-n; the harmonic numbers H_10, H_20, H_40 from OEIS A001008 (numerators)
//! and A002805 (denominators); order and equality against integer cross-multiplication; floor /
//! fractional part against Euclidean division; the f64 conversion against one IEEE division of two
//! exact integers. Degenerate inputs (zero denominator, division by zero, i64::MIN, overflow) each
//! have their stated result asserted.

use alice_det_math::Rational;
use core::cmp::Ordering;

fn r(n: i64, d: i64) -> Rational {
    match Rational::new(n, d) {
        Some(x) => x,
        None => panic!("test input {n}/{d} is not a fraction"),
    }
}

#[test]
fn lowest_terms_and_positive_denominator() {
    let x = r(6, -8);
    assert_eq!((x.numer(), x.denom()), (-3, 4));
    let y = r(-10, -4);
    assert_eq!((y.numer(), y.denom()), (5, 2));
    let z = r(0, -7);
    assert_eq!((z.numer(), z.denom()), (0, 1));
    assert_eq!(z, Rational::ZERO);
    assert_eq!(r(14, 7), Rational::integer(2));
}

#[test]
fn telescoping_sum_is_n_over_n_plus_one() {
    // oracle: 1/(k(k+1)) = 1/k - 1/(k+1), so the partial sum is 1 - 1/(n+1) = n/(n+1)
    let mut s = Rational::ZERO;
    for k in 1..=300_i64 {
        s = s
            .checked_add(r(1, k * (k + 1)))
            .expect("partial sums stay small");
        assert_eq!(s, r(k, k + 1), "n = {k}");
    }
}

#[test]
fn geometric_sum_of_halves() {
    // oracle: Σ_{k=0}^{n} 2^-k = 2 - 2^-n = (2^{n+1} - 1) / 2^n
    let mut s = Rational::ZERO;
    for n in 0..62_u32 {
        s = s.checked_add(r(1, 1_i64 << n)).expect("fits up to n = 61");
        assert_eq!(s, r((1_i64 << (n + 1)) - 1, 1_i64 << n), "n = {n}");
    }
    // the next term's sum has denominator 2^62 and numerator 2^63 - 1: still fits
    let s = s.checked_add(r(1, 1_i64 << 62)).expect("2^63 - 1 fits");
    assert_eq!((s.numer(), s.denom()), (i64::MAX, 1_i64 << 62));
}

#[test]
fn harmonic_numbers_match_oeis() {
    // oracle: OEIS A001008 / A002805
    let published = [
        (10, 7_381, 2_520),
        (20, 55_835_135, 15_519_504),
        (40, 2_078_178_381_193_813, 485_721_041_551_200),
    ];
    let mut s = Rational::ZERO;
    let mut k = 0_i64;
    for (n, num, den) in published {
        while k < n {
            k += 1;
            s = s.checked_add(r(1, k)).expect("H_40 fits");
        }
        assert_eq!((s.numer(), s.denom()), (num, den), "H_{n}");
    }
}

#[test]
fn harmonic_sum_ends_in_none_not_a_wrong_value() {
    // The denominator of H_n is lcm(1..n) divided by a small factor; it leaves i64 before n = 60.
    // Every step must either equal the exact value (checked by cross-multiplication against the
    // previous one) or be None.
    let mut s = Rational::ZERO;
    let mut saw_none = false;
    for k in 1..=80_i64 {
        match s.checked_add(r(1, k)) {
            Some(next) => {
                // next - s == 1/k  <=>  (next.n * s.d - s.n * next.d) * k == next.d * s.d
                let lhs = (i128::from(next.numer()) * i128::from(s.denom())
                    - i128::from(s.numer()) * i128::from(next.denom()))
                    * i128::from(k);
                assert_eq!(
                    lhs,
                    i128::from(next.denom()) * i128::from(s.denom()),
                    "k = {k}"
                );
                s = next;
            }
            None => {
                saw_none = true;
                break;
            }
        }
    }
    assert!(saw_none, "H_80 cannot fit in i64; the sum must report it");
}

#[test]
fn lesson_arithmetic() {
    // 1/2 + 1/3 = 5/6 (common denominator), 3/4 ÷ 2 = 3/8, 2/3 × 3/4 = 1/2, 5/6 - 1/3 = 1/2
    assert_eq!(r(1, 2).checked_add(r(1, 3)), Some(r(5, 6)));
    assert_eq!(r(3, 4).checked_div(Rational::integer(2)), Some(r(3, 8)));
    assert_eq!(r(2, 3).checked_mul(r(3, 4)), Some(r(1, 2)));
    assert_eq!(r(5, 6).checked_sub(r(1, 3)), Some(r(1, 2)));
    assert_eq!(r(-3, 5).checked_neg(), Some(r(3, 5)));
    assert_eq!(r(-3, 5).recip(), Some(r(-5, 3)));
}

#[test]
fn order_matches_cross_multiplication() {
    let mut vals = Vec::new();
    for n in -12_i64..=12 {
        for d in 1_i64..=12 {
            vals.push((n, d));
        }
    }
    for &(a, b) in &vals {
        for &(c, d) in &vals {
            let want = (a * d).cmp(&(c * b));
            assert_eq!(r(a, b).cmp(&r(c, d)), want, "{a}/{b} vs {c}/{d}");
            assert_eq!(
                r(a, b) == r(c, d),
                want == Ordering::Equal,
                "{a}/{b} == {c}/{d}"
            );
        }
    }
}

#[test]
fn order_of_values_one_ulp_apart_in_f64() {
    // 2^53+1 over 2^53 and 1 are the same f64 but different fractions
    let big = 1_i64 << 53;
    assert_eq!(r(big + 1, big).cmp(&Rational::ONE), Ordering::Greater);
    assert_eq!(r(big - 1, big).cmp(&Rational::ONE), Ordering::Less);
}

#[test]
fn floor_fract_mixed_match_euclidean_division() {
    for n in -40_i64..=40 {
        for d in 1_i64..=9 {
            let x = r(n, d);
            assert_eq!(x.floor(), n.div_euclid(d), "{n}/{d}");
            assert_eq!(x.fract(), r(n.rem_euclid(d), d), "{n}/{d}");
            let (w, f) = x.mixed();
            assert_eq!(Rational::integer(w).checked_add(f), Some(x), "{n}/{d}");
            assert!(f >= Rational::ZERO && f < Rational::ONE, "{n}/{d}");
        }
    }
    assert_eq!(r(7, 3).mixed(), (2, r(1, 3)));
    assert_eq!(r(-7, 3).mixed(), (-3, r(2, 3)));
}

#[test]
fn to_f64_is_one_correctly_rounded_division() {
    assert_eq!(r(3, 4).to_f64(), Some(0.75));
    assert_eq!(
        r(1, 3).to_f64().map(f64::to_bits),
        Some((1.0_f64 / 3.0).to_bits())
    );
    assert_eq!(
        r(-2, 7).to_f64().map(f64::to_bits),
        Some((-2.0_f64 / 7.0).to_bits())
    );
    let lim = 1_i64 << 53;
    assert_eq!(
        r(lim, 3).to_f64().map(f64::to_bits),
        Some((9_007_199_254_740_992.0_f64 / 3.0).to_bits())
    );
    assert_eq!(r(1, lim).to_f64(), Some(2.0_f64.powi(-53)));
    // beyond 2^53 one integer is not exact in f64: no value rather than two roundings
    assert_eq!(r(lim + 1, 2).to_f64(), None);
    assert_eq!(r(-(lim + 1), 2).to_f64(), None);
    assert_eq!(r(1, lim + 1).to_f64(), None);
}

#[test]
fn degenerate_inputs_have_their_stated_results() {
    // zero denominator: no value
    assert_eq!(Rational::new(1, 0), None);
    assert_eq!(Rational::new(0, 0), None);
    // division by zero and the reciprocal of zero: no value
    assert_eq!(r(1, 2).checked_div(Rational::ZERO), None);
    assert_eq!(Rational::ZERO.recip(), None);
    // i64::MIN / -1 = 2^63 does not fit
    assert_eq!(Rational::new(i64::MIN, -1), None);
    // i64::MIN / -2 = 2^62 does
    assert_eq!(
        Rational::new(i64::MIN, -2),
        Some(Rational::integer(1_i64 << 62))
    );
    // negating i64::MIN, and the reciprocal i64::MIN -> 1 / -2^63 (denominator 2^63): no value
    assert_eq!(Rational::integer(i64::MIN).checked_neg(), None);
    assert_eq!(Rational::integer(i64::MIN).recip(), None);
    // sums and products that leave i64: no value
    assert_eq!(Rational::integer(i64::MAX).checked_add(Rational::ONE), None);
    assert_eq!(Rational::integer(i64::MIN).checked_sub(Rational::ONE), None);
    assert_eq!(
        Rational::integer(1_i64 << 32).checked_mul(Rational::integer(1_i64 << 31)),
        None
    );
    assert_eq!(r(1, i64::MAX).checked_mul(r(1, 2)), None);
    // ...but a product whose reduced form fits is returned even when the raw product does not
    let big = r(i64::MAX, 3);
    assert_eq!(big.checked_mul(r(3, i64::MAX)), Some(Rational::ONE));
    // extremes compare without overflow
    assert_eq!(
        Rational::integer(i64::MIN).cmp(&Rational::integer(i64::MAX)),
        Ordering::Less
    );
    assert_eq!(r(1, i64::MAX).cmp(&r(1, i64::MAX - 1)), Ordering::Less);
}
