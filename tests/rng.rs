//! `rng::SplitMix64` against values written from the published algorithm.
//!
//! The tables below are printed by `scripts/gen_splitmix64_reference.py`, a separate Python
//! program that does not read the crate. One row is also checked against a value published
//! elsewhere (Rosetta Code, "Pseudo-random numbers/Splitmix64", seed 1234567).

use alice_det_math::rng::SplitMix64;

/// (seed, first 5 outputs)
const NEXT: &[(u64, [u64; 5])] = &[
    (
        0x0000000000000000,
        [
            0xe220a8397b1dcdaf,
            0x6e789e6aa1b965f4,
            0x06c45d188009454f,
            0xf88bb8a8724c81ec,
            0x1b39896a51a8749b,
        ],
    ),
    (
        0x0000000000000001,
        [
            0x910a2dec89025cc1,
            0xbeeb8da1658eec67,
            0xf893a2eefb32555e,
            0x71c18690ee42c90b,
            0x71bb54d8d101b5b9,
        ],
    ),
    (
        0x0123456789abcdef,
        [
            0x157a3807a48faa9d,
            0xd573529b34a1d093,
            0x2f90b72e996dccbe,
            0xa2d419334c4667ec,
            0x01404ce914938008,
        ],
    ),
    (
        0xffffffffffffffff,
        [
            0xe4d971771b652c20,
            0xe99ff867dbf682c9,
            0x382ff84cb27281e9,
            0x6d1db36ccba982d2,
            0xb4a0472e578069ae,
        ],
    ),
    (
        0x9e3779b97f4a7c15,
        [
            0x6e789e6aa1b965f4,
            0x06c45d188009454f,
            0xf88bb8a8724c81ec,
            0x1b39896a51a8749b,
            0x53cb9f0c747ea2ea,
        ],
    ),
];
/// (seed, n, first 8 results of below(n), outputs drawn in total)
const BELOW: &[(u64, u64, [u64; 8], u32)] = &[
    (0x7, 0x6, [0x3, 0x0, 0x0, 0x3, 0x4, 0x3, 0x4, 0x0], 8),
    (0x7, 0x64, [0x57, 0x4, 0x2e, 0x3, 0x4a, 0x5, 0x62, 0x52], 8),
    (0x2a, 0x1, [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0], 8),
    (0x2a, 0x3, [0x1, 0x1, 0x0, 0x0, 0x1, 0x0, 0x1, 0x2], 8),
    (
        0x63,
        0x8000000000000001,
        [
            0x55b2d034f041d2fa,
            0x2bbfa9247d3df542,
            0x3a3cecbc70ee19c2,
            0x5c95dc6d74de83d,
            0xd5bf86280de1313,
            0x92ea4feaa603f52,
            0x3f6a100664561dfd,
            0x40a3f1330ed3fbbc,
        ],
        16,
    ),
    (
        0x5,
        0x8000000000000001,
        [
            0x4097314d939736f7,
            0x7c4de41f1bcc1b20,
            0x2d78c130699ef2a,
            0x1a7b14876099d762,
            0x5fcee31d84578afa,
            0x7465d43b49216a16,
            0x7060adbb19711a55,
            0x54c31b03b5b3316a,
        ],
        17,
    ),
    (
        0x3,
        0xffffffffffffffff,
        [
            0x1d0b14e4db018fed,
            0xb3466f8a7b81a989,
            0x9cebe8a6d050dd01,
            0x12a764fb66abc9cf,
            0x37688dadcab79996,
            0xa2df7737091f4f07,
            0x2298eb42cbbefdb8,
            0xe3830d21dc859216,
        ],
        8,
    ),
];

const GOLDEN_GAMMA: u64 = 0x9e37_79b9_7f4a_7c15;

#[test]
fn next_u64_matches_the_reference_outputs() {
    let mut compared = 0;
    for &(seed, outs) in NEXT {
        let mut g = SplitMix64::new(seed);
        for (k, &want) in outs.iter().enumerate() {
            assert_eq!(g.next_u64(), want, "seed {seed:#x}, output {k}");
            compared += 1;
        }
        // The state moves by the constant once per output.
        assert_eq!(
            g.state(),
            seed.wrapping_add(5u64.wrapping_mul(GOLDEN_GAMMA))
        );
    }
    assert_eq!(compared, 25);
}

#[test]
fn seed_1234567_matches_the_published_sequence() {
    let mut g = SplitMix64::new(1_234_567);
    let got: Vec<u64> = (0..5).map(|_| g.next_u64()).collect();
    assert_eq!(
        got,
        [
            6_457_827_717_110_365_317,
            3_203_168_211_198_807_973,
            9_817_491_932_198_370_423,
            4_593_380_528_125_082_431,
            16_408_922_859_458_223_821,
        ]
    );
}

#[test]
fn below_matches_the_reference_and_its_draw_count() {
    let mut compared = 0;
    let mut rejected = 0;
    for &(seed, n, vals, draws) in BELOW {
        let mut g = SplitMix64::new(seed);
        for (k, &want) in vals.iter().enumerate() {
            let v = g.below(n).expect("n > 0");
            assert!(v < n);
            assert_eq!(v, want, "seed {seed:#x}, n {n:#x}, value {k}");
            compared += 1;
        }
        // The state tells how many outputs were drawn, rejected ones included.
        assert_eq!(
            g.state(),
            seed.wrapping_add(u64::from(draws).wrapping_mul(GOLDEN_GAMMA)),
            "seed {seed:#x}, n {n:#x}: outputs drawn"
        );
        rejected += draws - 8;
    }
    assert_eq!(compared, 8 * BELOW.len());
    // The table must exercise the rejection, or a plain `r % n` would pass it.
    assert!(rejected > 0, "no row of the table rejected an output");
}

#[test]
fn below_zero_is_none_and_keeps_the_state() {
    let mut g = SplitMix64::new(9);
    assert_eq!(g.below(0), None);
    assert_eq!(g, SplitMix64::new(9));
}

#[test]
fn a_copied_state_continues_the_sequence() {
    let mut a = SplitMix64::new(0xdead_beef);
    for _ in 0..3 {
        let _ = a.next_u64();
    }
    let mut b = SplitMix64::new(a.state());
    for _ in 0..10 {
        assert_eq!(a.next_u64(), b.next_u64());
    }
}
