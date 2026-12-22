// Copyright 2026 The num-rational-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

use num_rational::Ratio;
use num_traits::CheckedAdd;
use std::cmp::Ordering;
use std::ops::{Add, Div, Mul};

#[path = "../../src/times.rs"]
mod times;

fn main() {
    times::all();
}
