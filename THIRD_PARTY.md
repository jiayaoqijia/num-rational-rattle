# Third-party sources

What is new here is under the [GNU General Public License, version 3](LICENSE). This page lists what comes from
elsewhere, and whose terms still hold for it.

## The Rust crate `num-rational`

By The Rust Project Developers, under the [MIT](licenses/num-rational/LICENSE-MIT) or
[Apache-2.0](licenses/num-rational/LICENSE-APACHE) license, as you choose. Its source is at
[rust-num/num-rational](https://github.com/rust-num/num-rational).

| Files | Follow |
|:--|:--|
| `num_rational/src` | The interface of version 0.4.2: the type `Ratio`, the names, the signatures, and the way each function computes, step by step: lowest terms, the sums over the least common multiple, the products over the gcds, the comparison by integer parts and reciprocals, the rounding, and the checked arithmetic |

The code inside is new, but it takes the crate's steps in the crate's order, so that it overflows and panics where the
crate does. `tests/oracle` and `bench/rust` depend on the crate, and `cargo` downloads it. No copy of it is in this
repository.

## `num_integer` and `num_traits`, from num-integer-rattle and num-traits-rattle

The packages `num_integer` and `num_traits`, with their code, contracts and proofs, are copies of those in
[num-integer-rattle](https://github.com/jiayaoqijia/num-integer-rattle), which took `num_traits` from
[num-traits-rattle](https://github.com/jiayaoqijia/num-traits-rattle), unchanged, by the same authors as this
repository and under the same license. They follow the interfaces of the Rust crates `num-integer` and `num-traits`,
Copyright (c) 2014 The Rust Project Developers, under the MIT or Apache-2.0 license
([num-integer](licenses/num-integer), [num-traits](licenses/num-traits)).

## `num_bigint` and `digits`, from num-bigint-rattle

The packages `num_bigint` and `digits`, with their code, contracts and proofs, are copies of those in
[num-bigint-rattle](https://github.com/jiayaoqijia/num-bigint-rattle) at commit `3e3c03d`, unchanged, by the same
authors as this repository and under the same license. They follow the interface of the Rust crate `num-bigint` 0.4.8,
Copyright (c) 2014 The Rust Project Developers, under the MIT or Apache-2.0 license
([num-bigint](licenses/num-bigint)). Their long division is algorithm D of D. E. Knuth, *The Art of Computer
Programming*, volume 2, section 4.3.1, and their multiplication by halves is by A. Karatsuba and Y. Ofman.
`tests/oracle` depends on `num-bigint`, and `cargo` downloads it.

## The random numbers of the tests

`tests/vector_test/src/cases.rs` has SplitMix64, by Sebastiano Vigna, which is in the public domain.

## Needed to build

[Rattle](https://github.com/anthropics/rattle) and its standard library are under the Apache License 2.0. They aren't
part of this repository, but a program that you build contains parts of them.
