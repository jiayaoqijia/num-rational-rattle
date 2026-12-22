---
name: num-rational-rattle
description: "Use num-rational-rattle, proved rational numbers for Rattle. Use when Rattle code (.rt files) needs fractions of i32, i64, i128 or BigInt in lowest terms: making one with `new`, adding, subtracting, multiplying, dividing with methods or operators, checked arithmetic that gives `None` on overflow, comparing and sorting, rounding with floor, ceil, round and trunc, powers, printing or parsing; when porting Rust code that uses the `num-rational` crate's `Ratio`, `Rational32`, `Rational64` or `BigRational`; or when a proof has to reason about such results or their values."
license: GPL-3.0-only
---

# num-rational-rattle

The type `Ratio<T>` for `T` of `i32`, `i64` and `i128`, with the names `Rational32` and `Rational64`, and
`BigRational`, a `Ratio<BigInt>` that never overflows. Each function's contract gives its result as a pair of
integers, computed the way the crate computes it, and lemmas give the value of those pairs, so your own proofs can
build on them.

## Set up

Rattle builds on x86-64 Linux only. On another system, work in a Linux machine that has a built checkout of
[Rattle](https://github.com/anthropics/rattle). This library is proved with Rattle's commit `3237c1496`.

1. Look for a checkout of `num-rational-rattle`. If there is none, clone
   `https://github.com/jiayaoqijia/num-rational-rattle.git` beside the project.
2. Add this to the project's `MODULE.bazel`, with the real paths. Every module has to use the same `rattle`.

   ```starlark
   bazel_dep(name = "rattle")
   local_path_override(module_name = "rattle", path = "../rattle/rattle")

   bazel_dep(name = "num_rational_rattle")
   local_path_override(module_name = "num_rational_rattle", path = "../num-rational-rattle")
   ```

3. Add `"@num_rational_rattle//num_rational"` to the `deps` of the target in `BUILD.bazel`, beside
   `"@rattle//library/std"`, and `"@num_rational_rattle//num_bigint"` too for `BigRational`.

[`example`](../../example) is a whole program with contracts and their proofs. Copy from it, since every build of the
library checks it.

## Call it

```rattle
use num_rational::{Ratio, Rational64};

let x = Ratio::<i64>::new(6, 4);                  // 3/2: lowest terms, positive denominator
let sum = x.add(Ratio::<i64>::new(1, 3));         // 11/6
let maybe = x.checked_mul(&Ratio::<i64>::new(i64::MAX, 2));   // None: it overflows
let below = x.floor();                            // 1/1
let order = x.cmp(&sum);                          // Ordering::Less
let (n, d) = sum.into_raw();

let mut t = x + Ratio::<i64>::new(1, 3) * 2;      // operators, also with an integer on the right
t += 1;
let text = format!("{}", t);                       // "19/6"; "3" for 3/1
let parsed: Rational64 = "-6/4".parse().unwrap(); // -3/2
let cube = x.pow(-3);                             // 8/27
let big = BigRational::new(BigInt::from(10).pow(30), BigInt::from(4)) + BigRational::one();
```

- The methods `add`, `sub`, `mul`, `div` and `neg` take the ratios by value, which are `Copy`; `checked_*` and `cmp`
  take references. The traits `+`, `-`, `*`, `/`, `-x`, `+=` and the others call them. `BigRational`'s methods take
  references, and its traits take values.
- `Ord` puts a ratio with a denominator of 0 or below, which only `new_raw` makes, after all others, so that the order
  is total and `sort` works. `cmp` the method follows the crate's steps.
- `add`, `sub`, `mul`, `div`, `new` and the rounding panic where the crate panics: a denominator of 0, or an integer
  out of range along the way. Use `checked_add` and the others where the parts are large.

## Prove with it

A value is the pair `(numer, denom)` of `ℤ × ℤ`. The definitions are in
[`num_rational/specs/Lib.antt`](../../num_rational/specs/Lib.antt): `reduce`, `add`, `sub`, `mul`, `div`, `recip`,
`floor`, `ceil`, `round`, `trunc`, `fract`, `cmp`, `checked_join`, `checked_crossed` and `checked_div`, each with a
`...Panics` that says when the function panics.

| Function | Promise | Panics only if |
|:--|:--|:--|
| `new(n, d)`, `reduced` | `result ≡ specs.reduce n d`, and `Lowest result × Same result n d` | `ReducePanics bits n d`: `d` is 0, or negating a part overflows |
| `add`, `sub`, `mul`, `div` | `specs.add x y` and the others | `AddPanics bits x y` and the others |
| `checked_add`, `checked_sub` | `specs.checked_join bits (λ x y. x +ℤ y) x y` | `CheckedJoinPanics ...` |
| `checked_mul`, `checked_div` | `specs.checked_crossed bits ...`, `specs.checked_div bits x y` | the matching `...Panics` |
| `cmp`, `eq`, `lt` | `specs.cmp (specs.steps x y) x y` | `CmpPanics ...` |
| `floor`, `ceil`, `round`, `trunc`, `fract`, `recip` | `specs.floor x` and the others | the matching `...Panics` |
| `pow` | `specs.pow x e` | `PowPanics bits x e` |
| `Ord::cmp`, `==`, `<` | `specs.total_cmp x y` | `TotalPanics bits x y` |
| `Display` | the bytes `specs.ratio_text x` | never |
| `FromStr` (`i32`, `i64`) | `ParsesRatio max text result × ErrorSays (λ e. e.zero) max text result` | `ParseRatioPanics bits max text` |
| `BigRational`: `new`, `add`, `sub`, `mul`, `div`, `recip`, `cmp` | the same definitions | only a denominator of 0 |

`Lowest r` says that `r.1` is positive and `gcd |r.0| |r.1| = 1`, and `Same r n d` that `r.0 * d = n * r.1`. To use
them in a contract of your own, import the names in a `ghost { from Rattle.num_rational.specs use ... };` line, as
[`example/src/main.rt`](../../example/src/main.rt) does.

For the value of a result, use the lemmas of `Rattle.num_rational.specs.Lemmas.Meaning`. Each needs positive
denominators, as all ratios that `new` makes have:

| Lemma | Says |
|:--|:--|
| `add_meaning a b pa pb`, `sub_meaning` | `Lowest (add a b) × Same (add a b) (a.0 * b.1 + b.0 * a.1) (a.1 * b.1)`, and with `-` |
| `mul_meaning`, `div_meaning` (and `y.0 ≠ 0`) | the product `x.0 * y.0` over `x.1 * y.1`, the quotient `x.0 * y.1` over `x.1 * y.0` |
| `recip_meaning` (and `r.0 ≠ 0`) | `Same (recip r) r.1 r.0` |
| `cmp_meaning`, `cmp_less`, `cmp_equal` | `cmp` is `order (a.0 * b.1) (b.0 * a.1)` |
| `floor_meaning`, `ceil_meaning`, `trunc_meaning`, `round_meaning` | the integer `q` over 1, with `q * d ≤ n < (q + 1) * d` and the others |

`example`'s `total` proves its sum this way: `subst` along `known.add.ensures.value` into `add_meaning`.
`Rattle.num_rational.specs.Lemmas.Total.total_order` is the proof that `total_cmp` is a total order.

Rattle's own [skills](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/skills) say
how to write the proofs.
