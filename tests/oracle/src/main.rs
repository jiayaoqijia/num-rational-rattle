// Copyright 2026 The num-rational-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

//! Writes what the Rust crate `num-rational` 0.4.2 gives for each case of `tests/vector_test/src/cases.rs`, one line
//! for each case. A case that panics gives `panic`.

use num_bigint::BigInt;
use num_rational::{BigRational, Ratio};
use num_traits::{CheckedAdd, CheckedDiv, CheckedMul, CheckedSub, One, Signed, Zero};
use std::io::Write;

#[path = "../../vector_test/src/cases.rs"]
mod cases;

fn show<T: std::fmt::Display + Clone>(r: Ratio<T>) -> String {
    let (n, d) = r.into_raw();
    format!("{}/{}", n, d)
}

fn show_option<T: std::fmt::Display + Clone>(r: Option<Ratio<T>>) -> String {
    match r {
        Some(r) => show(r),
        None => "None".to_string(),
    }
}

macro_rules! parse_text {
    ($T:ty, $text:expr) => {{
        let text: String = $text;
        match text.parse::<Ratio<$T>>() {
            Ok(r) => show(r),
            Err(e) => if e.to_string().contains("zero") { "zero".to_string() } else { "invalid".to_string() },
        }
    }};
}

fn run_big(op: usize, a: i128, b: i128, c: i128, d: i128, lowest: bool) -> String {
    let x0 = BigRational::new_raw(BigInt::from(a), BigInt::from(b));
    let y0 = BigRational::new_raw(BigInt::from(c), BigInt::from(d));
    let x = if lowest { x0.reduced() } else { x0 };
    let y = if lowest { y0.reduced() } else { y0 };
    let zero = BigInt::from(0);
    let proper = *x.denom() > zero && *y.denom() > zero;
    match op {
        0 => show(BigRational::new(BigInt::from(a), BigInt::from(b))),
        1 => show(x.recip()),
        8 => format!("{}", x.is_integer()),
        9 => show(-x),
        14 => show(x + y),
        15 => show(x - y),
        16 => show(x * y),
        17 => show(x / y),
        22 => if proper { format!("{:?}", x.cmp(&y)) } else { "skip".to_string() },
        23 => if proper { format!("{}", x == y) } else { "skip".to_string() },
        24 => if proper { format!("{}", x < y) } else { "skip".to_string() },
        26 => format!("{}", x),
        29 => show(x + y),
        30 => show(x * BigInt::from(c)),
        31 => if proper { format!("{} {}", x < y, x == y) } else { "skip".to_string() },
        _ => "skip".to_string(),
    }
}

macro_rules! run {
    ($T:ty, $op:expr, $a:expr, $b:expr, $c:expr, $d:expr, $lowest:expr) => {{
        let x0 = Ratio::<$T>::new_raw($a as $T, $b as $T);
        let y0 = Ratio::<$T>::new_raw($c as $T, $d as $T);
        let x = if $lowest { x0.reduced() } else { x0 };
        let y = if $lowest { y0.reduced() } else { y0 };
        match $op {
            0 => show(Ratio::<$T>::new($a as $T, $b as $T)),
            1 => show(x.recip()),
            2 => show(x.floor()),
            3 => show(x.ceil()),
            4 => show(x.round()),
            5 => show(x.trunc()),
            6 => show(x.fract()),
            7 => format!("{}", x.to_integer()),
            8 => format!("{}", x.is_integer()),
            9 => show(-x),
            10 => show(Signed::abs(&x)),
            11 => show(Signed::signum(&x)),
            12 => format!("{}", Signed::is_positive(&x)),
            13 => format!("{}", Signed::is_negative(&x)),
            14 => show(x + y),
            15 => show(x - y),
            16 => show(x * y),
            17 => show(x / y),
            18 => show_option(CheckedAdd::checked_add(&x, &y)),
            19 => show_option(CheckedSub::checked_sub(&x, &y)),
            20 => show_option(CheckedMul::checked_mul(&x, &y)),
            21 => show_option(CheckedDiv::checked_div(&x, &y)),
            22 => format!("{:?}", x.cmp(&y)),
            23 => format!("{}", x == y),
            24 => format!("{}", x < y),
            25 => format!("{} {}", Zero::is_zero(&x), One::is_one(&x)),
            26 => format!("{}", x),
            28 => show(x.pow(cases::exponent($c))),
            29 => show(x + y),
            30 => show(x * ($c as $T)),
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

fn main() {
    let _ = cases::NAMES;
    std::panic::set_hook(Box::new(|_| {}));
    let stdout = std::io::stdout();
    let mut out = std::io::BufWriter::new(stdout.lock());
    for t in 0..cases::TYPES {
        for op in 0..cases::OPS {
            for i in 0..cases::COUNT {
                let (a, b, c, d, lowest) = cases::inputs(t, op, i);
                let line = std::panic::catch_unwind(|| {
                    if op == 27 && t == 0 {
                        parse_text!(i32, cases::text(a, b, c, i))
                    } else if op == 27 && t == 1 {
                        parse_text!(i64, cases::text(a, b, c, i))
                    } else if op == 27 {
                        "skip".to_string()
                    } else if t == 0 {
                        run!(i32, op, a, b, c, d, lowest)
                    } else if t == 1 {
                        run!(i64, op, a, b, c, d, lowest)
                    } else if t == 2 {
                        run!(i128, op, a, b, c, d, lowest)
                    } else if cases::big_has(op) {
                        run_big(op, a, b, c, d, lowest)
                    } else {
                        "skip".to_string()
                    }
                });
                match line {
                    Ok(line) => writeln!(out, "{}", line).unwrap(),
                    Err(_) => writeln!(out, "panic").unwrap(),
                }
            }
        }
    }
}
