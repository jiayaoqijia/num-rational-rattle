<p align="center">
  <img src="docs/logo.svg" width="112" alt="" />
</p>

<h1 align="center">num-rational-rattle</h1>

<p align="center">
  <strong>Rational numbers in lowest terms, proved to compute as the crate does and to have the value of the fractions</strong>
  <br />
  The Rust crate <a href="https://github.com/rust-num/num-rational"><code>num-rational</code></a>, rewritten in <a href="https://github.com/anthropics/rattle">Rattle</a>
</p>

<p align="center">
  <a href="#formal-verification"><img src="https://img.shields.io/badge/proofs-machine--checked-brightgreen" alt="proofs: machine-checked" /></a>
  <img src="https://img.shields.io/badge/unsafe-none-brightgreen" alt="unsafe: none" />
  <img src="https://img.shields.io/badge/axioms-none-brightgreen" alt="axioms: none" />
  <a href="#tests"><img src="https://img.shields.io/badge/tested%20against%20num--rational%200.4.2-346%2C261%20cases-blue" alt="tested against num-rational 0.4.2: 346,261 cases" /></a>
  <a href="#security"><img src="https://img.shields.io/badge/status-research%2C%20unaudited-orange" alt="status: research, unaudited" /></a>
</p>

<p align="center">
  <a href="https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56"><img src="https://img.shields.io/badge/Rattle-3237c1496-blue?logo=anthropic&amp;logoColor=white" alt="Rattle: 3237c1496" /></a>
  <a href="https://github.com/rust-num/num-rational"><img src="https://img.shields.io/badge/port%20of-num--rational-dea584?logo=rust&amp;logoColor=white" alt="port of: num-rational" /></a>
  <img src="https://img.shields.io/badge/platform-x86--64%20Linux-555555?logo=linux&amp;logoColor=white" alt="platform: x86-64 Linux" />
  <a href="#use-it-with-an-ai-model"><img src="https://img.shields.io/badge/AI%20skill-included-d97757?logo=claude&amp;logoColor=white" alt="AI skill: included" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-a42e2b?logo=gnu&amp;logoColor=white" alt="license: GPL-3.0" /></a>
</p>

<p align="center">
  <a href="#quickstart">Quickstart</a> &middot;
  <a href="#formal-verification">Formal verification</a> &middot;
  <a href="#what-it-took">What it took</a> &middot;
  <a href="#design">Design</a> &middot;
  <a href="#api">API</a> &middot;
  <a href="#tests">Tests</a> &middot;
  <a href="#benchmarks">Benchmarks</a> &middot;
  <a href="#use-it-with-an-ai-model">AI skill</a> &middot;
  <a href="#faq">FAQ</a>
</p>

---

> [!WARNING]
> **This is a research project, and it isn't ready for production.** Rattle is itself a research preview, and nobody
> has audited this code.

> [!IMPORTANT]
> **Proved:** every function takes the crate's steps over the integers, and panics only where one of them overflows or
> divides by 0. For ratios with a positive denominator, the arithmetic gives the value of the fractions in lowest
> terms, `cmp` the order of the cross products, and the rounding its inequalities. **Only tested:** that the steps are
> the crate's, in 346,261 cases.
> **Missing:** `isize`, floats, `Rem`, `Hash`, parsing of `Ratio<i128>` and of `BigRational`, and the rounding of
> `BigRational`; see [What is missing](#what-is-missing).
> **Limits:** the traits order a ratio with a denominator of 0 or below after all others, unlike the crate. Nothing is
> constant-time: don't use it on secret values.

`num-rational` gives Rust fractions: a numerator and a denominator, kept in lowest terms with a positive denominator.
Here `Ratio<i32>`, `Ratio<i64>` and `Ratio<i128>` are proved, for every input, to give the pair of integers that the
crate's own steps give, and to panic only where the crate does when overflow is checked. `BigRational`, over the
integers of any size of [num-bigint-rattle](https://github.com/jiayaoqijia/num-bigint-rattle), never overflows, and
panics only for a denominator of 0.

```rust
use num_bigint::BigInt;
use num_rational::{BigRational, Ratio};

let x = Ratio::<i64>::new(6, 4);                           // 3/2
let sum = x.add(Ratio::<i64>::new(1, 3));                  // 11/6
let product = Ratio::<i64>::new(-3, 4).mul(Ratio::<i64>::new(2, 9));   // -1/6
let r = Ratio::<i64>::new(-7, 2);                          // floor -4, ceil -3, round -4, trunc -3
let order = Ratio::<i64>::new(1, 3).cmp(&Ratio::<i64>::new(2, 7));     // Greater
let none = Ratio::<i64>::new(i64::MAX, 3).checked_mul(&Ratio::<i64>::new(5, 2));   // None

let mut total = Ratio::<i64>::new(1, 2) + Ratio::<i64>::new(1, 3) * 2;   // 7/6, and the traits sort
total += 1;                                                // 13/6, printed "13/6"
let parsed: Ratio<i64> = "-6/4".parse().unwrap();          // -3/2
let cube = Ratio::<i64>::new(2, 3).pow(-3);                // 27/8
let big = BigRational::new(BigInt::from(10).pow(30), BigInt::from(4));   // 25 · 10^28, over 1
```

| Claim | Basis |
|:--|:--|
| Each function gives the pair of integers that the crate's steps give, for every input of `i32`, `i64` and `i128` | **Proved** |
| `new` and `reduced` give lowest terms, with a positive denominator, and the same value | **Proved** |
| With positive denominators: `a + b` is (a.0·b.1 + b.0·a.1)/(a.1·b.1) in lowest terms, and so `-`, `*`, `/` and `recip`; `cmp` is the order of a.0·b.1 and b.0·a.1; `floor r` is the q with q·d ≤ n < (q+1)·d, and so `ceil`, `trunc` and `round` | **Proved** |
| `Ord` and `PartialEq` are a total order that agrees with `==`, so sorting works | **Proved** |
| `Display` writes `3/2`, or `3` for `3/1`, and `FromStr` reads it back, in lowest terms | **Proved** |
| `BigRational` gives the same as the above for `add`, `sub`, `mul`, `div`, `recip`, `cmp` and `Display`, and panics only for a denominator of 0 | **Proved** |
| It panics only where its contract says: a denominator of 0, a step out of range | **Proved** |
| Nothing reads or writes memory that it shouldn't, and every call ends | **Proved** |
| It gives the same results as the Rust crate in 346,261 cases, and the crate panics in 86,716 more | **Tested** |
| It takes 1.0 to 1.2 times the time the crate takes for arithmetic and `new`, 1.3 times for `cmp`, and 2 to 2.2 times for `floor` and `round` | **Measured**, on one machine |
| The time of a call doesn't depend on the values | **No**: it does |

The Rust crate is widely used. On 23 December 2026, crates.io counted 543 million downloads of it and 569 crates that
depend on it, among them `num`, `pyo3` and `nalgebra`.

## Features

- **Proved step by step.** The contracts speak of pairs of integers, and follow the crate's computation: the gcd and
  the least common multiple of [num-integer-rattle](https://github.com/jiayaoqijia/num-integer-rattle), and each
  multiplication that may overflow.
- **Lowest terms**: `new`, `reduced`, and the proof that the result is in lowest terms with the same value.
- **Arithmetic**: `add`, `sub`, `mul`, `div`, `neg`, `recip`, and `checked_add`, `checked_sub`, `checked_mul`,
  `checked_div`, which give `None` where a step overflows.
- **Comparison**: `cmp`, `eq` and `lt`, by the crate's way of integer parts and reciprocals, which never multiplies,
  with the proof that this is the order of the cross products.
- **Operators**: `+`, `-`, `*`, `/` and `-x`, also with an integer on the right, and `+=`, `-=`, `*=`, `/=`;
  `PartialEq`, `Eq`, `PartialOrd` and `Ord`, a total order, so that `sort` and `max` work.
- **Text and powers**: `Display`, `FromStr` and `pow`.
- **Rounding**: `floor`, `ceil`, `round`, `trunc`, `fract`, `to_integer`, with the proofs of their inequalities.
- **Of any size**: `BigRational`, with `new`, the arithmetic, `recip`, the operators, the order and `Display`.
- **Signs and parts**: `abs`, `signum`, `is_positive`, `is_negative`, `is_zero`, `is_one`, `is_integer`, `numer`,
  `denom`, `into_raw`, `from_integer`, `zero`, `one`.

## Quickstart

You need x86-64 Linux with AVX2, gcc, Python 3 and [Bazelisk](https://bazel.build/install/bazelisk), installed as
`bazel`. Rattle has no package manager and no binary release, so build its compiler from source first. That takes four
to six hours, needs [rustup](https://rustup.rs) and 32 GiB of memory, and has to be done once. Rattle's
[README](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/README.md#building-from-source)
says more.

```bash
# Rattle, at the commit that this repository is proved with
git clone https://github.com/anthropics/rattle.git
git -C rattle checkout 3237c1496
(cd rattle/antt && rustup target add x86_64-unknown-linux-musl)
(cd rattle/rattle && ./bootstrap.sh)
```

Then get this repository beside it:

```bash
git clone https://github.com/jiayaoqijia/num-rational-rattle.git
cd num-rational-rattle
```

Check every proof, run the example, and compare with the Rust crate:

```bash
bazel build //...
bazel run //example

# Write what the Rust crate gives for each test case. This needs only Rust.
mkdir -p tests/vectors
cargo run --release --manifest-path tests/oracle/Cargo.toml > tests/vectors/num-rational.txt

# Compare the proved program with it
bazel run //tests/vector_test -- $PWD/tests/vectors/num-rational.txt
```

The first build also checks the proofs of Rattle's standard library, which took about fifteen minutes on 8 cores.
This library's own proofs, with those of `num_integer` and `num_traits`, take a few minutes more.

### In your own project

Add both modules to your `MODULE.bazel`, with the paths of your checkouts:

```starlark
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "../rattle/rattle")
bazel_dep(name = "num_rational_rattle")
local_path_override(module_name = "num_rational_rattle", path = "../num-rational-rattle")
```

and depend on the library in your `BUILD.bazel`:

```starlark
load("@rattle//bazel:rules.bzl", "rattle_binary")

rattle_binary(
    name = "app",
    deps = [
        "@rattle//library/std",
        "@num_rational_rattle//num_rational",
    ],
)
```

## Formal verification

`bazel build` checks the proof of every contract, and makes no executable if one fails. The contracts rest on
definitions over pairs of integers, in [`num_rational/specs/Lib.antt`](num_rational/specs/Lib.antt). `|a|` is the
magnitude, `/` divides toward zero, and `gcd_of`, `lcm_of`, `div_floor` and `mod_floor` are those of `num_integer`:

```
Lowest r       = 0 < r.1  ×  gcd |r.0| |r.1| = 1
Same r n d     = r.0 * d = n * r.1
reduce n d     = if n = 0 then (0, 1) else if n = d then (1, 1)
                 else settle (n / gcd_of n d) (d / gcd_of n d)      -- settle negates both if the second is negative
add a b        = if a.1 = b.1 then reduce (a.0 + b.0) b.1
                 else reduce (a.0 * (l / a.1) + b.0 * (l / b.1)) l   where l = lcm_of a.1 b.1
mul a b        = reduce ((a.0 / gcd_of a.0 b.1) * (b.0 / gcd_of a.1 b.0))
                        ((a.1 / gcd_of a.1 b.0) * (b.1 / gcd_of a.0 b.1))
cmp fuel a b   = by the numerators if a.1 = b.1, by the denominators if a.0 = b.0,
                 else by div_floor, and then the other way round by cmp of (a.1, mod_floor a.0 a.1) and (b.1, ...)
floor r        = if cmp r 0 is Less then (r.0 - r.1 + 1) / r.1 else r.0 / r.1
```

Each function's contract gives its result as one of these, and says where it panics, as the crate's steps do with
overflow checked:

```rust
pub fn new(numer: i64, denom: i64) -> Ratio<i64>
    panics_only_if { specs.ReducePanics 64 numer denom }   -- denom is 0, or negating a part overflows
    ensures { result ≡ specs.reduce numer denom }
    ensures lowest { specs.Lowest result × specs.Same result numer denom }

pub fn add(self, rhs: Ratio<i64>) -> Ratio<i64>
    panics_only_if { specs.AddPanics 64 self rhs }         -- a product, the sum or the lcm is out of range
    ensures { result ≡ specs.add self rhs }

pub fn checked_mul(&self, rhs: &Ratio<i64>) -> Option<Ratio<i64>>
    panics_only_if { specs.CheckedCrossedPanics 64 self.now.0 self.now.1 rhs.now.0 rhs.now.1 }
    ensures { result ≡ specs.checked_crossed 64 self.now.0 self.now.1 rhs.now.0 rhs.now.1 }
```

```mermaid
flowchart LR
    src["<b>num_rational/src</b><br/>code with contracts"] --> rattle["<b>rattle</b><br/>the compiler"]
    specs["<b>num_rational/specs</b><br/>definitions over ℤ × ℤ"] --> rattle
    integer["<b>num_integer</b><br/>gcd, lcm, floors, proved"] --> rattle
    rattle --> goals["proof goals"]
    goals --> antt{"<b>AnTT</b><br/>the proof checker"}
    proofs["<b>num_rational/proofs</b><br/>answers to the goals"] --> antt
    antt -- "each goal is proved" --> exe["x86-64 executable"]
    antt -- "a goal is open" --> stop["no executable"]
    classDef good fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    classDef bad fill:#ffe3e3,stroke:#c92a2a,color:#1b1b1b
    class exe good
    class stop bad
```

### What the steps mean

The definitions above copy the crate's steps. Lemmas on them, in
[`num_rational/specs/Lemmas/Meaning.antt`](num_rational/specs/Lemmas/Meaning.antt), prove what those steps compute,
for ratios with a positive denominator, as all those that `new` makes have. With the contracts above, they say what each
function gives:

```
add_meaning   : 0 < a.1 → 0 < b.1 → Lowest (add a b) × Same (add a b) (a.0 * b.1 + b.0 * a.1) (a.1 * b.1)
sub_meaning   : 0 < a.1 → 0 < b.1 → Lowest (sub a b) × Same (sub a b) (a.0 * b.1 - b.0 * a.1) (a.1 * b.1)
mul_meaning   : 0 < x.1 → 0 < y.1 → Lowest (mul x y) × Same (mul x y) (x.0 * y.0) (x.1 * y.1)
div_meaning   : 0 < x.1 → 0 < y.1 → y.0 ≠ 0 → Lowest (div x y) × Same (div x y) (x.0 * y.1) (x.1 * y.0)
recip_meaning : 0 < r.1 → r.0 ≠ 0 → Same (recip r) r.1 r.0 × (Lowest r → Lowest (recip r))
cmp_meaning   : 0 < a.1 → 0 < b.1 → cmp (steps a b) a b = order (a.0 * b.1) (b.0 * a.1)
floor_meaning : 0 < r.1 → (floor r).1 = 1 × (q * r.1 ≤ r.0 < (q + 1) * r.1)              where q = (floor r).0
ceil_meaning  : 0 < r.1 → (ceil r).1 = 1  × ((q - 1) * r.1 < r.0 ≤ q * r.1)               where q = (ceil r).0
trunc_meaning : 0 < r.1 → (trunc r).1 = 1 × the floor's inequalities for r.0 ≥ 0, the ceiling's below 0
round_meaning : 0 < r.1 → (round r).1 = 1 × (2q - 1) * r.1 ≤ 2 r.0 < (2q + 1) * r.1, for r.0 ≥ 0,
                and with < and ≤ the other way round below 0, so a half goes away from 0
```

The traits order by `total_cmp`, which is `cmp` for two ratios with a positive denominator, and puts a ratio that
`new_raw` made with a denominator of 0 or below after all others, all equal to each other. That keeps the laws of a
total order true for every value, as Rattle's `Ord` asks, and [`Total.antt`](num_rational/specs/Lemmas/Total.antt)
proves them: `cross_trans` gives transitivity from the cross products. The crate compares such ratios by its steps,
and its order isn't total there.

### What is proved

| Function | Promise | Panics only if |
|:--|:--|:--|
| `new`, `reduced` | `reduce`, in lowest terms, of the same value | the denominator is 0, or negating a part overflows |
| `add`, `sub` | `add`, `sub` | the lcm, a scaled numerator or the sum is out of range, a denominator is 0, or `new` panics |
| `mul`, `div` | `mul`, `div` | a gcd or a product is out of range, a gcd is 0, or `new` panics |
| `checked_add`, `checked_sub`, `checked_mul`, `checked_div` | `None` where a product, sum or negation overflows, else the result of the above | a gcd is out of range, or a division by 0 that the crate also makes |
| `cmp`, `eq`, `lt` | `cmp` | a division by 0, or `MIN / -1`, in a step |
| `floor`, `ceil`, `round`, `trunc`, `fract`, `to_integer` | `floor`, `ceil`, `round`, `trunc`, `fract` | a step is out of range, or a denominator is 0 |
| `recip`, `neg`, `abs`, `signum` | `recip`, the numerator negated, and the crate's sign tests | 0 for `recip`, or negating overflows |
| `numer`, `denom`, `into_raw`, `new_raw`, `from_integer`, `zero`, `one`, `is_*` | the parts, and the crate's tests | never |
| `+`, `-`, `*`, `/`, with a ratio or an integer on the right, and `+=`, `-=`, `*=`, `/=` | `add`, `sub`, `mul`, `div` | where the method panics |
| `Ord`, `PartialOrd`, `PartialEq`, `Eq` | `total_cmp`, a total order | where `cmp` panics, for two proper ratios |
| `pow` | the power of the numerator and of the denominator, of the reciprocal for a negative exponent | a power is out of range, or 0 to a negative power |
| `Display` | `n`, or `n/d` where d isn't 1 | never |
| `FromStr`, for `i32` and `i64` | `Ok (reduce n d)` exactly where the text is an integer `n`, or `n/d` with integers around the first `/` and d ≠ 0; else `Err`, whose `is_zero_denominator` is true exactly where the text is `n/0` | where `new` panics on what it read |
| `BigRational`: `new`, `add`, `sub`, `mul`, `div`, `recip`, `neg`, the operators | `reduce`, `add`, `sub`, `mul`, `div`, `recip`, so the lemmas above hold | a denominator, or a ratio to divide by, is 0 |
| `BigRational`: `cmp`, the order traits, `Display` | `total_cmp`, by the cross products, and the text above | never |

The loop of `cmp` carries an invariant that some fuel, at least the sum of the sizes of the denominators that are
left, gives with `cmp` the order of the two ratios, turned round once for each step. Each step makes that sum smaller,
since the remainder rounded down is smaller than the divisor.

### What the proofs rest on

> [!NOTE]
> Formal verification is never absolute. It moves the trust from the code to a smaller set of things.

- **The definitions and the contracts.** A proof shows that the code does what they say, not that they say what you
  want. They are the part to review: those in [`num_rational/src`](num_rational/src) and the definitions in
  [`num_rational/specs/Lib.antt`](num_rational/specs/Lib.antt), about 290 lines. They copy the crate's steps,
  and the lemmas of `Meaning.antt` prove what those steps compute; the tests compare them with the crate.
- **`num_integer` and `num_traits`**, with their proofs, from num-integer-rattle, and **`num_bigint`** with `digits`,
  from num-bigint-rattle.
- **Rattle.** The proof is as good as AnTT's checker, the front end that reads the source, the contracts of the
  standard library, and the model of the processor and of Linux. Rattle's [threat model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
  lists these, with the holes that are known.
- **The whole program.** Rattle gives its guarantee to an executable, and the contracts of a library hold in one that
  it has verified. [`tests/vector_test`](tests/vector_test) is such a program.

The proofs say nothing about how long a call takes. [SOUNDNESS.md](SOUNDNESS.md) has the whole list.

## What it took

Lines, without comments and blank ones:

| Part | Code | Contracts and specification | Proofs |
|:--|--:|--:|--:|
| `num_rational` | 927 | 433 | 1,934 |
| `num_integer`, from [num-integer-rattle](https://github.com/jiayaoqijia/num-integer-rattle) | 626 | 167 | 1,167 |
| `num_traits`, from [num-traits-rattle](https://github.com/jiayaoqijia/num-traits-rattle) | 1,540 | 632 | 1,033 |
| `num_bigint`, from [num-bigint-rattle](https://github.com/jiayaoqijia/num-bigint-rattle) | 1,878 | 579 | 1,628 |
| `digits`, the loops below `num_bigint` | 1,059 | 482 | 5,622 |

Most of the code was proved by Rattle's default tactic, once the specification followed the code step by step. The
proofs by hand are those of lowest terms, where the gcd has to fit in the type and both parts are divided by it, and
the loop of `cmp`, with its fuel and the lemma that a remainder rounded down is smaller than its divisor. The meaning
of the steps took most of the new proofs: that `cmp`'s steps of integer parts and reciprocals keep the order of the
cross products, and that each sum over an lcm and each product over two gcds has the value of the fractions.

## Design

`Ratio<T>` is generic, with its model, the pair of its parts. The functions are written once in a macro and given to
`i32`, `i64` and `i128`, as the crate's are generic over `Integer`, and once more for `BigInt`, where no step can
overflow. The crate's recursion in `cmp` is a loop here. The operator traits call the methods of the same names, and
an integer on the right is made a ratio by `from_integer`, as in the crate. Each function takes the crate's steps in the same order, with each
multiplication, addition and negation checked, as the crate built with overflow checks does. The tests leave out the
cases where the crate panics.

## API

| Part | Available |
|:--|:--|
| Making one | `new`, `new_raw`, `from_integer`, `zero`, `one`, `reduced` |
| Parts | `numer`, `denom`, `into_raw`, `to_integer`, `is_integer`, `is_zero`, `is_one` |
| Arithmetic | `add`, `sub`, `mul`, `div`, `neg`, `recip`, `abs`, `signum` |
| Checked | `checked_add`, `checked_sub`, `checked_mul`, `checked_div` |
| Comparison | `cmp`, `eq`, `lt`, `is_positive`, `is_negative` |
| Rounding | `floor`, `ceil`, `round`, `trunc`, `fract` |
| Powers | `pow` |
| Traits | `Add`, `Sub`, `Mul`, `Div`, also with `T` on the right, `AddAssign`, `SubAssign`, `MulAssign`, `DivAssign`, also with `T`, `Neg`, `PartialEq`, `Eq`, `PartialOrd`, `Ord`, `Display`, `FromStr` for `i32` and `i64` |
| `BigRational` | `new`, `new_raw`, `from_integer`, `numer`, `denom`, `zero`, `one`, `is_zero`, `is_integer`, `neg`, `recip`, `add`, `sub`, `mul`, `div`, `cmp`, and the traits above but `FromStr` |
| Types | `Ratio<i32>`, `Ratio<i64>`, `Ratio<i128>`, `Rational32`, `Rational64`, `BigRational` |

### What is missing

- `Ratio<isize>` and `Rational`, and the unsigned and smaller types.
- `Rem`, `Hash`, `from_float`, `approximate_float` and the conversions to floats.
- `FromStr` for `Ratio<i128>`, since Rattle's `i128` has no `FromStr` yet, and for `BigRational`.
- For `BigRational`: `floor`, `ceil`, `round`, `trunc`, `fract`, `abs`, `signum`, `pow` and the checked arithmetic.

### What is different

- The traits order a ratio with a denominator of 0 or below, which only `new_raw` makes, after all others. The crate
  compares it by its steps.
- A panic ends the program, as Rattle's panics do. The crate unwinds.
- Where the crate overflows silently in a release build, this library always panics. The test compares with the crate
  built with overflow checks.

## Use it with an AI model

[`skills/num-rational-rattle`](skills/num-rational-rattle/SKILL.md) is a skill for Claude Code and other tools that
read [Agent Skills](https://agentskills.io). It tells the model how to add the library to a project, what each function
promises, and how to use that in a proof. In Claude Code:

```
/plugin marketplace add jiayaoqijia/num-rational-rattle
/plugin install num-rational-rattle@num-rational-rattle
```

Or copy the folder into your tool's folder of skills:

```bash
mkdir -p ~/.claude/skills
cp -r skills/num-rational-rattle ~/.claude/skills/
```

Then ask for what you need, for example:

> Scale a recipe by a fraction, and prove that each amount is in lowest terms.

Rattle's own [two skills](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/skills)
help with the language and its proofs, so install them too.

## Layout

| Folder | Contents |
|:--|:--|
| [`num_rational/src`](num_rational/src) | The code, with its contracts |
| [`num_rational/specs`](num_rational/specs) | The definitions, and lemmas on lowest terms, `cmp`, the meaning of each step, the total order and parsing |
| [`num_rational/proofs`](num_rational/proofs) | The proofs |
| [`num_integer`](num_integer), [`num_traits`](num_traits) | gcd, lcm, floor division and the integer traits, with their proofs, from num-integer-rattle |
| [`num_bigint`](num_bigint), [`digits`](digits) | Integers of any size, with their proofs, from num-bigint-rattle |
| [`example`](example) | Fractions in lowest terms, arithmetic and rounding, to start from |
| [`skills`](skills) | The [skill for AI models](#use-it-with-an-ai-model) |
| [`tests/oracle`](tests/oracle) | A Rust program that writes what the Rust crate gives |
| [`tests/vector_test`](tests/vector_test) | The test cases, and the proved program that compares |
| [`bench`](bench) | The benchmarks, here and in Rust |
| [`tools`](tools) | The script that copies the answers to each type |

## Tests

The same [source](tests/vector_test/src/cases.rs) makes the cases for the Rust crate and for this library: for each of
`i32`, `i64`, `i128` and `BigRational`, 4,000 cases of each of 32 operations, 512,000 in all. A case takes two ratios,
with parts that are small, at the ends of the range, products of small numbers or random, as they are or first put in
lowest terms. The operations are the functions, `Display`, `FromStr` on text that is well formed or not, `pow`, and
the operators with a ratio and with an integer on the right. 79,023 cases aren't compared: those of functions that
`BigRational` or `i128` doesn't have, and comparisons with a ratio of denominator 0 or below, where the crate's order
isn't total. The Rust crate 0.4.2, built with overflow checks, writes a line for each, or `panic`, and the proved program
compares its own lines with those. Where the crate panics, the case isn't run here: the contracts say where this
library panics, and those are proved.

```
i32    0 wrong
i64    0 wrong
i128   0 wrong
big    0 wrong
vector_test: 346261 passed, 0 failed, 86716 where the crate panics, 79023 not compared
```

The [quickstart](#quickstart) has the commands.

<details>
<summary><b>Planted bugs</b></summary>

Each bug below was put into the code, one at a time, and the build refused it: a contract goal stayed open, or a
proof by hand failed at the values where the bug shows. The originals pass again after each one.

| Function | Bug |
|---|---|
| `new` | makes the denominator positive, but not the numerator |
| `new` | gives 1/2 for equal parts |
| `add` | forgets `rhs` when the denominators are equal |
| `sub` | puts the difference over the wrong denominator |
| `mul` | forgets to divide `rhs.denom` by the gcd |
| `div` | multiplies by the numerator, not the denominator |
| `recip` | gives a positive ratio back unchanged |
| `floor` | forgets the one below 0 |
| `ceil` | forgets the one |
| `round` | sends a half with an even denominator toward zero |
| `cmp` | reverses the order of equal positive denominators |
| `checked_add` | puts the sum over the wrong denominator |
| `checked_div` | forgets to negate the numerator in its reduction |
| `is_positive` | takes a negative numerator over a positive denominator for positive |
| `signum` | gives 1 for a negative ratio |
| `Ord::cmp` | puts a ratio with a denominator of 0 before a proper one |
| `PartialEq::eq` | takes `Less` for equal |
| `a + n` | adds n/2 for an integer n |
| `a *= n` | forgets n |
| `-a` | forgets to negate |
| `Display` | writes a colon for the slash |
| `pow` | takes the reciprocal for a positive exponent |
| `pow`'s loop | multiplies once too often |
| `FromStr` | keeps the slash in the denominator's text |
| `FromStr` | calls a zero denominator not well formed |
| `FromStr` | calls a text with no slash a zero denominator |
| `BigRational::new` | forgets to divide the denominator by the gcd |
| `BigRational::add` | forgets `rhs` when the denominators are equal |
| `BigRational::mul` | forgets to divide `rhs.denom` by the gcd |
| `BigRational::recip` | forgets the sign of a negative ratio |
| `BigRational::cmp` | reverses the cross products |
| `BigRational`'s `Display` | writes the denominator first |

</details>

## Benchmarks

Best of 7 runs, and the best of three such, nanoseconds a call, over 1,024 pairs of `Ratio<i64>` in lowest terms with
parts below 2^20, on one x86-64 Linux machine. The Rust crate is built with LTO and one codegen unit, and once more
with AVX2.

| Operation | This port | Rust | Rust, AVX2 |
|---|---:|---:|---:|
| `new` | 117 | 97.3 | 101 |
| `add` | 339 | 344 | 325 |
| `mul` | 440 | 441 | 443 |
| `div` | 455 | 425 | 452 |
| `checked_add` | 356 | 350 | 329 |
| `cmp` | 56.1 | 43.7 | 49.6 |
| `floor` | 68.9 | 31.1 | 29.5 |
| `round` | 230 | 114 | 123 |

`floor`, `ceil` and `round` compare with 0 through the whole of `cmp`, where the crate's compiler can fold that
comparison away.

`cargo run --release --manifest-path bench/rust/Cargo.toml` and `bazel run //bench` time the same source.

## FAQ

### Is it ready for production?

No. Rattle is a research preview, and this code has had no security audit and has no users yet.

### Can I use it from Rust or C?

No. Rattle looks like Rust, but it's a language of its own, and there is no C interface. Use `num-rational` there.

### Why are the operators methods?

Rattle has no operator traits with contracts yet, so `x + y` is written `x.add(y)`, and so on. The names are those of
the crate's traits, so the same source compiles with the crate when the traits are in scope, as
[`bench/rust`](bench/rust) does.

### Do I have to read the proofs?

No. Each build checks them, and refuses a proof with a hole or with an axiom that the build file doesn't list. None
is listed here. Read the contracts in `src` and the definitions in `specs`.

### What happens if I change the code?

The build fails until the proofs fit again. `bazel run //num_rational:num_rational.dev` is faster than a build and
lists the goals that are open, but it gives no verdict. The answers are written for `i64`, and
[`tools/rational_proofs.py`](tools/rational_proofs.py) copies them to the other types.

### Why is there no CI badge?

There is no CI. Checking the proofs needs a large machine, so each version is built and tested on a Linux machine
before it is pushed.

## Security

Nobody has audited this code. If you think that you have found a security bug, please report it
[privately](https://github.com/jiayaoqijia/num-rational-rattle/security/advisories/new), and not in a public issue.
[SECURITY.md](SECURITY.md) says what counts as one. A contract that is proved but says the wrong thing does.

## Contributing

Issues and pull requests are welcome. [CONTRIBUTING.md](CONTRIBUTING.md) says what a change needs.

## License and credits

num-rational-rattle is free software under the [GNU General Public License, version 3](LICENSE). You may use, study,
change and share it. If you distribute a program that contains it, that program has to be under a compatible license,
with its source.

The interface follows [`num-rational`](https://github.com/rust-num/num-rational), which is under the MIT or Apache-2.0
license, as you choose. Its authors have no part in this port. [THIRD_PARTY.md](THIRD_PARTY.md) says what comes from
where.

The layout of this page follows [mlkem-native](https://github.com/pq-code-package/mlkem-native) and
[ETH2030](https://github.com/alt-research/eth2030).
