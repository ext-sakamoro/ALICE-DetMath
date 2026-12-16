#!/usr/bin/env python3
"""Reference values for `rng::SplitMix64`, written from the published algorithm.

SplitMix64 (Steele, Lea, Flood, "Fast splittable pseudorandom number
generators", OOPSLA 2014), in the form of Vigna's splitmix64.c: the state moves
by 0x9e3779b97f4a7c15, the output is the state run through
z ^= z >> 30; z *= 0xbf58476d1ce4e5b9; z ^= z >> 27; z *= 0x94d049bb133111eb; z ^= z >> 31.

`below(n)` takes outputs until one is at least (2^64 - n) mod n and returns it
mod n (Lemire's threshold), so every residue is equally likely.

This script does not read the crate. It prints Rust constants for tests/rng.rs.
"""
M = (1 << 64) - 1
GOLDEN = 0x9E3779B97F4A7C15


def mix(z):
    z = ((z ^ (z >> 30)) * 0xBF58476D1CE4E5B9) & M
    z = ((z ^ (z >> 27)) * 0x94D049BB133111EB) & M
    return z ^ (z >> 31)


class SplitMix64:
    def __init__(self, seed):
        self.state = seed & M

    def next_u64(self):
        self.state = (self.state + GOLDEN) & M
        return mix(self.state)

    def below(self, n):
        threshold = ((1 << 64) - n) % n
        draws = 0
        while True:
            r = self.next_u64()
            draws += 1
            if r >= threshold:
                return r % n, draws


def main():
    print("/// (seed, first 5 outputs)")
    print("const NEXT: &[(u64, [u64; 5])] = &[")
    for seed in [0, 1, 0x0123_4567_89AB_CDEF, M, GOLDEN]:
        g = SplitMix64(seed)
        outs = ", ".join(f"0x{g.next_u64():016x}" for _ in range(5))
        print(f"    (0x{seed:016x}, [{outs}]),")
    print("];")
    print("/// (seed, n, first 8 results of below(n), outputs drawn in total)")
    print("const BELOW: &[(u64, u64, [u64; 8], u32)] = &[")
    for seed, n in [(7, 6), (7, 100), (42, 1), (42, 3), (99, (1 << 63) + 1), (5, (1 << 63) + 1), (3, M)]:
        g = SplitMix64(seed)
        vals, total = [], 0
        for _ in range(8):
            v, d = g.below(n)
            vals.append(v)
            total += d
        print(f"    (0x{seed:x}, 0x{n:x}, [{', '.join(f'0x{v:x}' for v in vals)}], {total}),")
    print("];")


if __name__ == "__main__":
    main()
