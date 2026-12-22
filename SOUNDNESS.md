# What the proofs show

Rattle checks a proof about each program that it builds. This page says what the proofs here claim, what they rest on
and what they leave open. Rattle's own [threat
model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
has the details.

## What is proved

**Each function gives the pair of integers that the crate's steps give.** For every input of `Ratio<i32>`,
`Ratio<i64>` and `Ratio<i128>`, the result is that of the definitions in
[`num_rational/specs/Lib.antt`](num_rational/specs/Lib.antt): `reduce`, `add`, `sub`, `mul`, `div`, `recip`,
`floor`, `ceil`, `round`, `trunc`, `fract`, `cmp`, and the checked forms `checked_join`, `checked_crossed` and
`checked_div`, which give `None` exactly where a step of the crate's checked arithmetic overflows.

**`BigRational` does the same, without overflow.** `new`, `add`, `sub`, `mul`, `div` and `recip` of `Ratio<BigInt>`
give the same definitions, and panic only where a denominator, or a ratio to divide by, is 0.

**The steps have the value of the fractions.** Lemmas in
[`num_rational/specs/Lemmas/Meaning.antt`](num_rational/specs/Lemmas/Meaning.antt) prove, for ratios with a positive
denominator: `add a b` is in lowest terms with the value `(a.0 * b.1 + b.0 * a.1) / (a.1 * b.1)`, and likewise `sub`,
`mul` (`a.0 * b.0` over `a.1 * b.1`), `div` and `recip`; `cmp` is the order of `a.0 * b.1` and `b.0 * a.1`; `floor r`
is the integer `q` with `q * d ≤ n < (q + 1) * d`, and `ceil`, `trunc` and `round` by their inequalities, with a half
rounded away from 0.

**The order traits are lawful.** `Ord`, `PartialOrd`, `PartialEq` and `Eq` follow `total_cmp`, proved a total order
in [`Total.antt`](num_rational/specs/Lemmas/Total.antt): `cmp` on ratios with a positive denominator, and the others
after them, all equal. So `==` agrees with the order, and sorting works.

**Text.** `Display` writes `n`, or `n/d` where `d` isn't 1. `FromStr` for `i32` and `i64` gives `Ok` exactly where
the text is an integer, or two integers around the first `/` with a second that isn't 0, and then the ratio in lowest
terms; an `Err` says whether the denominator was 0.

**`new` and `reduced` give lowest terms of the same value.** Their result has a positive denominator, parts whose gcd
is 1, and the value of `numer / denom`: `result.0 * denom = numer * result.1`.

**It panics only where its contract says.** Each function has a `panics_only_if`: a denominator of 0, a gcd, lcm,
product, sum or negation out of range, or `MIN / -1`, at the step where the crate's code would overflow with overflow
checked. A caller that excludes these gets no panic.

**Everything ends.** The loop of `cmp` has a measure, the sum of the sizes of the denominators that are left.

**Every program that Bazel builds here has no undefined behaviour, whatever its input.** Those are the ones in
`example`, `tests/vector_test` and `bench`. None reads or writes out of bounds, overflows where Rust would panic, or
uses freed or uninitialised memory.

- The proof covers a program with every crate below it, and with Rattle's standard library.
- It reaches down to the x86-64 executable.
- No crate here has an `unsafe` block, calls foreign code, sets `proved = False`, lists modules as `unproved` or adds an
  axiom.

A program of yours that uses the library needs its own build, and gets its own proof.

## What is not proved

| Question | What there is instead |
|:--|:--|
| **Does a call take the same time for every value?** | **No.** Nothing about time is proved, and `cmp` and the gcd run longer for some values. Don't use it on secret values where timing matters |
| Do the steps have the value of the fractions for a ratio with a denominator of 0 or below, which only `new_raw` makes? | No theorem says so. The lemmas need positive denominators |
| Do the crate's order and this one agree for such a ratio? | No. The traits here put it after all others, so that the order is total; the crate's steps don't give a total order there, and the tests leave those cases out |
| **Tested only**: nothing of what the library has. Missing: `isize`, `Rem`, `Hash`, floats, `FromStr` for `i128` and `BigRational`, and the rounding, `pow` and checked arithmetic of `BigRational` | They aren't here |
| Does it behave as the Rust crate does? | The tests give the same results in every case where the crate doesn't panic. Where it panics, the case isn't run here, and only the contracts speak |
| Is it fast? | [Benchmarks](README.md#benchmarks), and nothing is proved |
| Can a program run out of memory or stack? | Nothing. Either one ends the program, and the theorem allows that |

## What the proofs rest on

- **The definitions.** About 290 lines in `num_rational/specs/Lib.antt`, written by hand to follow the crate's steps,
  and the definitions of `num_integer`, `num_traits` and `num_bigint`. The lemmas on them are proved, but say only what
  their statements say: read those of `Meaning.antt`. `gcd` and its laws are those of AnTT's library.
- **The contracts.** A proof shows that the code does what they say, not that they say what you want.
- **AnTT**, which checks the proofs. It is new.
- **Rattle's front end**, which turns the source into the form that the proofs are about. It isn't proved correct, and
  is known to compile some programs wrongly. Such a program still gets its proof, but of something other than what the
  source says. The tests run a program that was proved, so they would show a wrong result.
- **The definitions** of what that form means, the logic, and the contracts of the standard library, such as those of
  `checked_mul` and `checked_neg`.
- **The machine model**: an x86-64-v3 processor and Linux, as Rattle describes them.
- **The build**: Rattle's own executable, Bazel and its caches.

## Known problems

- Rattle is a research preview. Its authors list known holes, such as stale proof caches, and expect more.
- The proofs were checked with commit `3237c1496` of Rattle only, and on one kind of machine.

## Check it yourself

The [quickstart](README.md#quickstart) has the steps. Trust Bazel's exit status: `bazel build //...` ends with 0 only
if every proof was accepted. If any axiom was used, Rattle prints it and lists it in `NAME.verdict.axioms`. There
should be none.
