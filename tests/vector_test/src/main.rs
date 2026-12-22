// Copyright 2026 The num-rational-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Goes over the cases of cases.rs and compares what this library gives with each line of the file named on the
// command line, which tests/oracle wrote. Where the crate panics the line is `panic`, and the case is not run here:
// the contracts say where this library panics, and a build proves them.

use num_bigint::BigInt;
use num_rational::{BigRational, Ratio};
use std::cmp::Ordering;

mod cases;

macro_rules! show {
    ($r:expr) => {{
        let (n, d) = $r.into_raw();
        format!("{}/{}", n, d)
    }};
}

macro_rules! show_option {
    ($r:expr) => {
        match $r {
            Some(r) => show!(r),
            None => "None".to_string(),
        }
    };
}

fn order_text(o: Ordering) -> String {
    match o {
        Ordering::Less => "Less".to_string(),
        Ordering::Equal => "Equal".to_string(),
        Ordering::Greater => "Greater".to_string(),
    }
}

macro_rules! parse_text {
    ($T:ty, $text:expr) => {{
        let text: String = $text;
        match text.as_str().parse::<Ratio<$T>>() {
            Ok(r) => show!(r),
            Err(e) => if e.is_zero_denominator() { "zero".to_string() } else { "invalid".to_string() },
        }
    }};
}

// What the big ratios give, for the operations that they have.
fn run_big(op: usize, a: i128, b: i128, c: i128, d: i128, lowest: bool) -> String {
    let x0 = BigRational::new_raw(BigInt::from(a), BigInt::from(b));
    let y0 = BigRational::new_raw(BigInt::from(c), BigInt::from(d));
    let x = if lowest { BigRational::new(BigInt::from(a), BigInt::from(b)) } else { x0 };
    let y = if lowest { BigRational::new(BigInt::from(c), BigInt::from(d)) } else { y0 };
    let proper = x.denom() > &BigInt::zero() && y.denom() > &BigInt::zero();
    match op {
        0 => show_big(BigRational::new(BigInt::from(a), BigInt::from(b))),
        1 => show_big(x.recip()),
        8 => format!("{}", x.is_integer()),
        9 => show_big(x.neg()),
        14 => show_big(x.add(&y)),
        15 => show_big(x.sub(&y)),
        16 => show_big(x.mul(&y)),
        17 => show_big(x.div(&y)),
        22 => if proper { order_text(x.cmp(&y)) } else { "skip".to_string() },
        23 => if proper { format!("{}", x == y) } else { "skip".to_string() },
        24 => if proper { format!("{}", x < y) } else { "skip".to_string() },
        26 => format!("{}", x),
        29 => show_big(x + y),
        30 => show_big(x * BigInt::from(c)),
        31 => if proper { format!("{} {}", x < y, x == y) } else { "skip".to_string() },
        _ => "skip".to_string(),
    }
}

fn show_big(r: BigRational) -> String {
    format!("{}/{}", r.numer(), r.denom())
}

macro_rules! run {
    ($T:ty, $op:expr, $a:expr, $b:expr, $c:expr, $d:expr, $lowest:expr, $i:expr) => {{
        let _ = $i;
        let x0 = Ratio::<$T>::new_raw($a as $T, $b as $T);
        let y0 = Ratio::<$T>::new_raw($c as $T, $d as $T);
        let x = if $lowest { x0.reduced() } else { x0 };
        let y = if $lowest { y0.reduced() } else { y0 };
        match $op {
            0 => show!(Ratio::<$T>::new($a as $T, $b as $T)),
            1 => show!(x.recip()),
            2 => show!(x.floor()),
            3 => show!(x.ceil()),
            4 => show!(x.round()),
            5 => show!(x.trunc()),
            6 => show!(x.fract()),
            7 => format!("{}", x.to_integer()),
            8 => format!("{}", x.is_integer()),
            9 => show!(x.neg()),
            10 => show!(x.abs()),
            11 => show!(x.signum()),
            12 => format!("{}", x.is_positive()),
            13 => format!("{}", x.is_negative()),
            14 => show!(x.add(y)),
            15 => show!(x.sub(y)),
            16 => show!(x.mul(y)),
            17 => show!(x.div(y)),
            18 => show_option!(x.checked_add(&y)),
            19 => show_option!(x.checked_sub(&y)),
            20 => show_option!(x.checked_mul(&y)),
            21 => show_option!(x.checked_div(&y)),
            22 => order_text(x.cmp(&y)),
            23 => format!("{}", x.eq(&y)),
            24 => format!("{}", x.lt(&y)),
            25 => format!("{} {}", x.is_zero(), x.is_one()),
            26 => format!("{}", x),
            28 => show!(x.pow(cases::exponent($c))),
            29 => show!(x + y),
            30 => show!(x * ($c as $T)),
            31 => {
                if *x.denom() > 0 && *y.denom() > 0 {
                    format!("{} {}", x < y, x == y)
                } else {
                    "skip".to_string()
                }
            }
            _ => "skip".to_string(),
        }
    }};
}

// The end of the line that starts at `from`.
fn line_end(data: &[u8], from: usize) -> usize {
    let mut i = from;
    while i < data.len() && data[i] != b'\n' {
        i += 1;
    }
    i
}

fn main() {
    let path = match std::env::args().nth(1) {
        Some(path) => path,
        None => {
            println!("name the file that tests/oracle wrote");
            std::process::exit(2);
        }
    };
    let data = match std::fs::read(&path) {
        Ok(data) => data,
        Err(_) => {
            println!("cannot read {}", path);
            std::process::exit(2);
        }
    };
    let mut passed = 0;
    let mut failed = 0;
    let mut panics = 0;
    // Cases that one type has no operation for, and comparisons with an improper ratio, where the crate's order is
    // not a total one.
    let mut skipped = 0;
    let mut from = 0;
    for t in 0..cases::TYPES {
        let mut wrong = 0;
        for op in 0..cases::OPS {
            for i in 0..cases::COUNT {
                let end = line_end(&data, from);
                if from >= data.len() {
                    failed += 1;
                } else if &data[from..end] == b"panic" {
                    panics += 1;
                } else if &data[from..end] == b"skip" {
                    skipped += 1;
                } else {
                    let (a, b, c, d, lowest) = cases::inputs(t, op, i);
                    let line = if op == 27 && t == 0 {
                        parse_text!(i32, cases::text(a, b, c, i))
                    } else if op == 27 && t == 1 {
                        parse_text!(i64, cases::text(a, b, c, i))
                    } else if op == 27 {
                        "skip".to_string()
                    } else if t == 0 {
                        run!(i32, op, a, b, c, d, lowest, i)
                    } else if t == 1 {
                        run!(i64, op, a, b, c, d, lowest, i)
                    } else if t == 2 {
                        run!(i128, op, a, b, c, d, lowest, i)
                    } else if cases::big_has(op) {
                        run_big(op, a, b, c, d, lowest)
                    } else {
                        "skip".to_string()
                    };
                    if line.as_bytes() == &data[from..end] {
                        passed += 1;
                    } else {
                        failed += 1;
                        wrong += 1;
                        if wrong <= 5 {
                            println!("{} op {} case {}: {} {} {} {} {}", cases::NAMES[t], op, i, a, b, c, d, lowest);
                            println!("  here:  {}", line);
                            println!("  crate: {}", String::from_utf8_lossy(&data[from..end]));
                        }
                    }
                }
                from = end + 1;
            }
        }
        println!("{:<6} {} wrong", cases::NAMES[t], wrong);
    }
    if from < data.len() {
        println!("the file has more lines than there are cases");
        failed += 1;
    }
    println!(
        "vector_test: {} passed, {} failed, {} where the crate panics, {} not compared",
        passed, failed, panics, skipped
    );
    if failed != 0 || passed < 2 {
        std::process::exit(1);
    }
}
