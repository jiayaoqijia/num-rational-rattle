// Copyright 2026 The num-rational-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// The cases of the vector test: for each type, an operation, two ratios as they are given to `new_raw`, and whether
// both are put in lowest terms first. This file compiles here and in tests/oracle, so that both sides go over the same
// cases. Each side runs them with its own `run` and writes one line for each.

pub const TYPES: usize = 4;

pub const NAMES: [&str; 4] = ["i32", "i64", "i128", "big"];

pub const OPS: usize = 32;

// The cases for each operation and type.
pub const COUNT: usize = 4000;

pub struct Random {
    state: u64,
}

impl Random {
    pub fn new(seed: u64) -> Random {
        Random { state: seed }
    }

    pub fn next(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    // A number in the range of a type of `bits` bits: small, near an end of the range, a product of small numbers so
    // that there are common divisors, or any.
    pub fn number(&mut self, bits: u32) -> i128 {
        let max: i128 = if bits == 32 {
            i32::MAX as i128
        } else if bits == 64 {
            i64::MAX as i128
        } else {
            i128::MAX
        };
        let min: i128 = -max - 1;
        let kind = self.next() % 6;
        let high = self.next() as u128;
        let low = self.next() as u128;
        let wide = (high.wrapping_shl(64) | low) as i128;
        let top = wide.wrapping_shr(128 - bits);
        if kind == 0 {
            (self.next() % 41) as i128 - 20
        } else if kind == 1 {
            max - (self.next() % 4) as i128
        } else if kind == 2 {
            min + (self.next() % 4) as i128
        } else if kind == 3 {
            let mut x: i128 = 1;
            let count = self.next() % 8;
            let mut k = 0;
            while k < count {
                let factor = (self.next() % 30 + 1) as i128;
                let y = x.wrapping_mul(factor);
                if y / factor == x && y <= max && y >= min {
                    x = y;
                }
                k += 1;
            }
            if self.next() % 2 == 0 { x } else { -x }
        } else if kind == 4 {
            let shift = (self.next() % 32) as u32;
            top.wrapping_shr(shift)
        } else {
            top
        }
    }
}

// The inputs of case `i` of operation `op` for type `t`: numerator and denominator of each ratio, and whether to put
// them in lowest terms first.
pub fn inputs(t: usize, op: usize, i: usize) -> (i128, i128, i128, i128, bool) {
    let bits: u32 = if t == 0 { 32 } else if t == 1 { 64 } else { 128 };
    let seed = (t as u64).wrapping_mul(1_000_003).wrapping_add((op as u64).wrapping_mul(10_007)).wrapping_add(i as u64);
    let mut random = Random::new(seed);
    let a = random.number(bits);
    let b = random.number(bits);
    let c = random.number(bits);
    let d = random.number(bits);
    let lowest = random.next() % 3 != 0;
    (a, b, c, d, lowest)
}

// The text that case `i` of `parse` reads: a whole number, a ratio, or one that is not well formed.
pub fn text(a: i128, b: i128, c: i128, i: usize) -> String {
    if i % 4 == 0 {
        format!("{}", a)
    } else if i % 4 == 1 {
        format!("{}/{}", a, b)
    } else if i % 4 == 2 {
        format!("{}/{}/{}", a, b, c)
    } else {
        format!("{}/", a)
    }
}

// The exponent of case `c` of `pow`, from -4 to 4.
pub fn exponent(c: i128) -> i32 {
    (c.rem_euclid(9) as i32) - 4
}

// Whether the big ratios have this operation, as the fixed ones do.
pub fn big_has(op: usize) -> bool {
    op == 0 || op == 1 || op == 8 || op == 9 || (op >= 14 && op <= 17) || (op >= 22 && op <= 24) || op == 26
        || op == 29 || op == 30 || op == 31
}
