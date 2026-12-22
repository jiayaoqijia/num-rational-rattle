#!/usr/bin/env python3
# Copies the answers written for `Ratio<i64>` to the other types. Each file in num_rational/proofs that has a line
# `-- ---- i64` keeps what stands above it, and gets the part below it once for each type, with the type's name and
# width put in. Invariants.antt also gets its `given` imports. Run it from the repository's root after changing the
# i64 part.
import pathlib
import re

TYPES = [("i64", "64"), ("i32", "32"), ("i128", "128")]
MARK = "-- ---- "


def body_of(text):
    head, rest = text.split(MARK + "i64\n", 1)
    # The i64 part ends where the next type's part starts.
    body = re.split(r"\n" + re.escape(MARK) + r"[a-z0-9]+\n", "\n" + rest)[0].lstrip("\n")
    return head, body.rstrip("\n") + "\n"


def for_type(body, name, bits):
    body = body.replace("impl-Ratio-i64-", "impl-Ratio-" + name + "-")
    return re.sub(r"(?<=[ (])64(?=[ )\n])", bits, body)


for path in sorted(pathlib.Path("num_rational/proofs").glob("*.antt")):
    text = path.read_text()
    if MARK + "i64\n" not in text:
        continue
    head, body = body_of(text)
    if path.name == "Invariants.antt":
        names = ", ".join("impl-Ratio-" + n + "-cmp-given" for n, _ in TYPES)
        head = re.sub(r"from Rattle\.num_rational\.crate\.given use .*\n",
                      "from Rattle.num_rational.crate.given use " + names + "\n", head)
    parts = [MARK + name + "\n\n" + for_type(body, name, bits) for name, bits in TYPES]
    path.write_text(head + "\n".join(parts))
