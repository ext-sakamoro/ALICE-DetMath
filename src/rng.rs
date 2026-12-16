//! A reproducible integer random sequence: [`SplitMix64`].
//!
//! For rules that must give the same result on every machine from the same seed (a game's battle
//! rolls, a test's random inputs). It is not for secrets: the state is the last output's preimage
//! under a fixed bijection, so the sequence is predictable from one output.
//!
//! The algorithm is `SplitMix64` (Steele, Lea and Flood, "Fast splittable pseudorandom number
//! generators", OOPSLA 2014) in the form of Vigna's `splitmix64.c`: the state moves by the odd
//! constant `0x9e37_79b9_7f4a_7c15` and the output is the new state through two
//! xor-shift-multiply rounds. [`SplitMix64::below`] returns an integer in `0..n` with every value
//! equally likely, by rejecting outputs under `(2^64 - n) mod n` (Lemire's threshold) and taking
//! the rest `mod n`. Everything is wrapping `u64` arithmetic, so the module has no float and no
//! function pin; `tests/rng.rs` checks it against values written from the published algorithm by
//! a separate program.

/// `SplitMix64` state. Two generators with the same state give the same sequence.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SplitMix64 {
    state: u64,
}

const GOLDEN_GAMMA: u64 = 0x9e37_79b9_7f4a_7c15;

impl SplitMix64 {
    /// A generator whose state is `seed`; every `u64` is a valid seed.
    #[must_use]
    pub const fn new(seed: u64) -> Self {
        Self { state: seed }
    }

    /// The current state: `SplitMix64::new(g.state())` continues `g`'s sequence.
    #[must_use]
    pub const fn state(&self) -> u64 {
        self.state
    }

    /// The next output.
    #[must_use = "the output is the only effect besides moving the state"]
    pub const fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(GOLDEN_GAMMA);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    /// An integer in `0..n`, every value equally likely; `None` when `n` is 0 (no state moves).
    ///
    /// Takes outputs until one is at least `(2^64 - n) mod n` and returns it `mod n`, so the number
    /// of outputs used depends on the values drawn (at most 2 on average for any `n`).
    #[must_use = "the value is the only effect besides moving the state"]
    pub fn below(&mut self, n: u64) -> Option<u64> {
        if n == 0 {
            return None;
        }
        let threshold = n.wrapping_neg() % n;
        loop {
            let r = self.next_u64();
            if r >= threshold {
                return Some(r % n);
            }
        }
    }
}
