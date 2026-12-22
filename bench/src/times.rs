// Copyright 2026 The num-rational-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Times the main functions over 1,024 pairs of ratios of `i64`, in lowest terms, with parts below 2^20. This file also
// compiles against the Rust crate `num-rational`, with which it compares: see README.md. The crate's side brings the
// traits `Add`, `Mul` and `Div` and `CheckedAdd` in scope, where this library has methods of the same names.

use super::*;
use std::hint::black_box;
use std::time::Instant;

const RUNS: usize = 7;
const COUNT: usize = 1024;

// The best of the runs, each over all the pairs `rounds` times, in hundredths of a nanosecond for one call.
fn time(name: &str, rounds: usize, mut f: impl FnMut(usize) -> u64) {
    let mut best = u128::MAX;
    let mut sink: u64 = 0;
    for _ in 0..RUNS {
        let start = Instant::now();
        for _ in 0..rounds {
            for i in 0..COUNT {
                sink = sink.wrapping_add(f(i));
            }
        }
        let took = start.elapsed().as_nanos();
        if took < best {
            best = took;
        }
    }
    black_box(sink);
    let hundredths = best * 100 / (rounds * COUNT) as u128;
    println!("{:<28} {:>7}.{:02} ns", name, hundredths / 100, hundredths % 100);
}

pub fn all() {
    let mut state: u64 = 1;
    let mut n: Vec<i64> = Vec::new();
    let mut d: Vec<i64> = Vec::new();
    for _ in 0..2 * COUNT {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        n.push(((state >> 44) as i64) - (1 << 19));
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        d.push(((state >> 45) as i64) + 1);
    }
    let mut x: Vec<Ratio<i64>> = Vec::new();
    let mut y: Vec<Ratio<i64>> = Vec::new();
    for i in 0..COUNT {
        x.push(Ratio::<i64>::new(n[i], d[i]));
        y.push(Ratio::<i64>::new(n[COUNT + i], d[COUNT + i]));
    }
    time("new i64", 20, |i| *Ratio::<i64>::new(black_box(n[i]), black_box(d[i])).numer() as u64);
    time("add i64", 20, |i| *black_box(x[i]).add(black_box(y[i])).numer() as u64);
    time("mul i64", 20, |i| *black_box(x[i]).mul(black_box(y[i])).numer() as u64);
    time("div i64", 20, |i| *black_box(x[i]).div(black_box(y[i])).numer() as u64);
    time("checked_add i64", 20, |i| match black_box(x[i]).checked_add(&black_box(y[i])) {
        Some(r) => *r.numer() as u64,
        None => 0,
    });
    time("cmp i64", 50, |i| match black_box(x[i]).cmp(&black_box(y[i])) {
        Ordering::Less => 1,
        Ordering::Equal => 2,
        Ordering::Greater => 3,
    });
    time("floor i64", 100, |i| *black_box(x[i]).floor().numer() as u64);
    time("round i64", 50, |i| *black_box(x[i]).round().numer() as u64);
}
