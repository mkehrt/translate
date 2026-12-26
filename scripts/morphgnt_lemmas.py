#!/usr/bin/env python3
"""Write the distinct lemmas of MorphGNT files as a JSON list of Perseus Beta Code.

Reads MorphGNT SBLGNT files (https://github.com/morphgnt/sblgnt), takes the
lemma column (the 7th, space-separated), converts each lemma from Unicode
Greek to Perseus-style Beta Code as used in the LSJ entry keys, and prints
the distinct results as a JSON list, in order of first appearance. The output
is meant for `extract_lsj_entries --keys`.

Usage: morphgnt_lemmas.py FILE [FILE ...] > lemmas.json
   e.g. morphgnt_lemmas.py data/sblgnt/64-Jn-morphgnt.txt > john_lemmas.json

Conversion, matching the LSJ keys:
  - lowercase Latin letters for Greek letters (θ=q, ξ=c, χ=x, ψ=y, ω=w, η=h,
    φ=f); both sigmas are "s".
  - a capital is "*" followed by its diacritics and then the letter:
    Ἀβραάμ -> *)abraa/m.
  - diacritics follow the letter in the order: breathing ) (, accent / \\ =,
    diaeresis +, iota subscript |. So ᾧ -> w(=| and ἀΐδιος -> a)i/+dios.

A lemma with an optional movable ending in parentheses, such as οὕτω(ς) or
ἔξεστι(ν), is output in both forms (ou(/tw and ou(/tws).
"""

import json
import re
import sys
import unicodedata

LETTERS = {
    "α": "a", "β": "b", "γ": "g", "δ": "d", "ε": "e", "ζ": "z", "η": "h",
    "θ": "q", "ι": "i", "κ": "k", "λ": "l", "μ": "m", "ν": "n", "ξ": "c",
    "ο": "o", "π": "p", "ρ": "r", "σ": "s", "ς": "s", "τ": "t", "υ": "u",
    "φ": "f", "χ": "x", "ψ": "y", "ω": "w", "ϝ": "v",
}

# Combining marks, with their Beta Code and their position in the output order.
MARKS = {
    "\u0313": (")", 0),   # smooth breathing (psili)
    "\u0314": ("(", 0),   # rough breathing (dasia)
    "\u0301": ("/", 1),   # acute
    "\u0300": ("\\", 1),  # grave
    "\u0342": ("=", 1),   # circumflex (perispomeni)
    "\u0308": ("+", 2),   # diaeresis
    "\u0345": ("|", 3),   # iota subscript (ypogegrammeni)
}


def to_beta(word):
    """Convert one Unicode Greek word to Perseus Beta Code."""
    out = []
    letter = None    # (beta letter, is capital) of the letter being built
    marks = []

    def flush():
        if letter is None:
            return
        beta, capital = letter
        ms = "".join(m for m, _ in sorted(marks, key=lambda x: x[1]))
        out.append("*" + ms + beta if capital else beta + ms)

    for ch in unicodedata.normalize("NFD", word):
        if ch in MARKS:
            if letter is None:
                raise ValueError(f"diacritic with no letter in {word!r}")
            marks.append(MARKS[ch])
            continue
        lower = ch.lower()
        if lower not in LETTERS:
            raise ValueError(f"unexpected character {ch!r} (U+{ord(ch):04X}) in {word!r}")
        flush()
        letter = (LETTERS[lower], ch != lower)
        marks = []
    flush()
    return "".join(out)


def expand_optional(lemma):
    """οὕτω(ς) -> [οὕτω, οὕτως]; a lemma without parentheses -> [lemma]."""
    m = re.fullmatch(r"([^()]*)\(([^()]*)\)([^()]*)", lemma)
    if not m:
        return [lemma]
    before, optional, after = m.groups()
    return [before + after, before + optional + after]


def main(argv):
    if len(argv) < 2:
        print(__doc__.strip(), file=sys.stderr)
        return 2
    seen = {}
    for path in argv[1:]:
        with open(path, encoding="utf-8") as f:
            for lineno, line in enumerate(f, 1):
                cols = line.split()
                if not cols:
                    continue
                if len(cols) != 7:
                    print(f"{path}:{lineno}: expected 7 columns, got {len(cols)}",
                          file=sys.stderr)
                    return 1
                for lemma in expand_optional(cols[6]):
                    seen.setdefault(to_beta(lemma), None)
    json.dump(list(seen), sys.stdout, ensure_ascii=False, indent=2)
    sys.stdout.write("\n")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
