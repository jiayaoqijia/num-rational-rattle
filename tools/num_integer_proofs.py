#!/usr/bin/env python3
# Writes num_integer/proofs/Answers.antt: the answers that each impl owes, the same for each type with its names put
# in. Run it from the repository's root after changing the answers below.
import pathlib

UNSIGNED = [("u8", "64"), ("u16", "64"), ("u32", "64"), ("u64", "64"), ("usize", "64"), ("u128", "128")]
SIGNED = [("i8", "64"), ("i16", "64"), ("i32", "64"), ("i64", "64"), ("isize", "64"), ("i128", "128")]

# Each answer: (goal suffix, body). {T} is the type, {W} the width of the core, {D} the divisor impl prefix.
SIGNED_ANSWERS = [
    ("div_floor-returns", "grind (integers, floor_is known.args.self!.now known.args.other!.now known.if-other!-eq0.is)"),
    ("mod_floor-returns", "grind (integers, mod_floor_is known.args.self!.now known.args.other!.now known.if-other!-eq0.is)"),
    ("div_ceil-returns", "grind (integers, ceil_is known.args.self!.now known.args.other!.now known.if-other!-eq0.is)"),
    ("div_mod_floor-returns",
     "grind (integers, floor_is known.args.self!.now known.args.other!.now known.if-other!-eq0.is,\n"
     "      mod_floor_is known.args.self!.now known.args.other!.now known.if-other!-eq0.is)"),
]
LCM_FACTS = ("known.a!.is, known.b!.is, known.unsigned_abs.ensures.value, known.unsigned_abs-2.ensures.value,\n"
             "      known.gcd_u{W}-g!.ensures.value, known.checked_mul.ensures.value, known.in-Some.is")
LCM_SIGNED = ("let a_pos : 0 < known.a!.result = grind (integers, known.a!.is, known.unsigned_abs.ensures.value, {NZ}) in\n"
              "    let same = lcm_is known.a!.result known.b!.result a_pos in\n")
SIGNED_ANSWERS += [
    ("lcm-panic!abort-allowed",
     "λ _ fits.\n    " + LCM_SIGNED.replace("{NZ}", "known.if-self!-eq0.is") +
     "    absurd (grind (integers, same, fits, known.if-product!.is, " + LCM_FACTS + "))"),
    ("lcm-returns", LCM_SIGNED.replace("{NZ}", "known.if-self!-eq0.is") + "    grind (integers, same, " + LCM_FACTS + ")"),
    ("gcd_lcm-panic!abort-then-product!-allowed",
     "λ _ fits.\n    " + LCM_SIGNED.replace("{NZ}", "known.if-a!-eq0.is") +
     "    absurd (grind (integers, same, fits.1, known.if-product!.is, " + LCM_FACTS + "))"),
    ("gcd_lcm-returns", LCM_SIGNED.replace("{NZ}", "known.if-a!-eq0.is") + "    grind (integers, same, " + LCM_FACTS + ")"),
]
NONE_FACTS = ("known.a!.is, known.b!.is, known.unsigned_abs.ensures.value, known.unsigned_abs-2.ensures.value,\n"
              "      known.gcd_u{W}-g!.ensures.value, known.checked_mul.ensures.value, known.in-None.is")
WIDE_SIGNED = [
    ("lcm-panic!abort-in-None-allowed",
     "λ _ fits.\n    " + LCM_SIGNED.replace("{NZ}", "known.if-self!-eq0.is") +
     "    absurd (grind (integers, same, fits, " + NONE_FACTS + "))"),
    ("gcd_lcm-panic!abort-in-None-allowed",
     "λ _ fits.\n    " + LCM_SIGNED.replace("{NZ}", "known.if-a!-eq0.is") +
     "    absurd (grind (integers, same, fits.1, " + NONE_FACTS + "))"),
]
ROOTS_SIGNED = [
    ("nth_root-cast-result-then-self!-ge0",
     "grind (integers, root_below known.root_u{W}.result known.args.n! (positive_part known.args.self!.now)\n"
     "      (omega only (known.if-n!-eq0.is)) known.root_u{W}.ensures.value.0)"),
    ("nth_root-returns-then-n!-eq1", "grind (integers, known.if-n!-eq1.is, pow_one)"),
    ("nth_root-cast-result-3",
     "let far : 2 ≤ known.args.n! = omega only (known.if-n!-eq0.is, known.if-n!-eq0-2.is, known.if-n!-eq1.is) in\n"
     "    let small = root_small known.root_u{W}-2.result known.args.n! known.unsigned_abs.result far\n"
     "      known.root_u{W}-2.ensures.value.0 in\n"
     "    grind (integers, small, known.unsigned_abs.ensures.value, known.unsigned_abs.range)"),
    ("nth_root-overflow_neg-result",
     "let far : 2 ≤ known.args.n! = omega only (known.if-n!-eq0.is, known.if-n!-eq0-2.is, known.if-n!-eq1.is) in\n"
     "    let small = root_small known.root_u{W}-2.result known.args.n! known.unsigned_abs.result far\n"
     "      known.root_u{W}-2.ensures.value.0 in\n"
     "    grind (integers, small, known.unsigned_abs.ensures.value, known.unsigned_abs.range)"),
]
ROOTS_UNSIGNED = [
    ("nth_root-cast-result-2",
     "grind (root_below known.root_u{W}.result known.args.n! known.args.self!.now (omega only (known.if-n!-eq0.is))\n"
     "      known.root_u{W}.ensures.value.0)"),
]
UNSIGNED_ANSWERS = [
    ("gcd_lcm-nonzero_div-other!",
     "elim known.not-then-self!-eq0.branch [\n"
     "      | inl way ↦ grind (known.g!.is, known.gcd_u{W}.ensures.value,\n"
     "          gcd_more known.args.self!.now known.args.other!.now (omega only (way.if-self!-eq0.is)))\n"
     "      | inr way ↦ grind (known.g!.is, known.gcd_u{W}.ensures.value,\n"
     "          gcd_positive known.args.self!.now known.args.other!.now (omega only (way.if-other!-eq0.is)))\n"
     "    ]"),
]


# Goals that the default tactic proves for some types.
SKIP = {("u64", "nth_root-cast-result-2"), ("usize", "nth_root-cast-result-2"), ("u128", "nth_root-cast-result-2")}


def block(kind, ty, w, answers):
    out = []
    for suffix, body in answers:
        name = f"{kind}-impl-{'Integer' if kind == 'divisors' else 'Roots'}-for-{ty}-{suffix}"
        if (ty, suffix) in SKIP:
            continue
        out.append(f"pub {name} : needs.{name}-goal\n{name} known =\n    {body.replace('{W}', w)}\n")
    return out


def main():
    answers = []
    for ty, w in SIGNED:
        answers += block("divisors", ty, w, SIGNED_ANSWERS)
    for ty, w in UNSIGNED:
        answers += block("divisors", ty, w, UNSIGNED_ANSWERS)
    for ty, w in SIGNED[3:]:
        answers += block("divisors", ty, w, WIDE_SIGNED)
    for ty, w in SIGNED:
        answers += block("roots", ty, w, ROOTS_SIGNED)
    for ty, w in UNSIGNED:
        answers += block("roots", ty, w, ROOTS_UNSIGNED)
    names = [a.split(" ", 2)[1] for a in answers]
    head = """-- Copyright 2026 The num-integer-rattle Authors
-- SPDX-License-Identifier: GPL-3.0-only

-- The answers that each impl owes. `tools/impl_proofs.py` writes this file: an answer is the same for each type,
-- with the type's names put in.
from RattleGenerated.Prelude use ThisTarget
mod Answers {𝓁} ⦃this_target : ThisTarget⦄ where

use Rattle.num_integer.crate.needs {𝓁} as needs
from Rattle.num_integer.specs.Lemmas.Divisors use gcd_below, gcd_more, gcd_positive, lcm_is, lcm_mul
from Rattle.num_integer.specs.Lemmas.Floors use ceil_is, floor_is, mod_floor_is
from Rattle.num_integer.specs.Lemmas.Powers use le_power, pow_one, root_below, root_small\nfrom RattleIntegers.Integer use positive_part\nfrom RattleGenerated.Prelude use inl, inr, ◌<◌, ◌≤◌, ℕ
from RattleIntegers.Proofs.Integer use integers

"""
    pathlib.Path("num_integer/proofs/Answers.antt").write_text(head + "\n".join(answers))


main()
