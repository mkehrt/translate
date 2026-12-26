# Lemma list format (version 1)

An intermediate JSON format listing the lemmas of a Greek text, for looking
them up in LSJ. Each lemma appears once, with the forms it takes in the text
and the morphology of each form. It does not record where the words occur:
the plan is to join this list with LSJ, and then join the result back to the
original text by form and lemma.

The format is independent of where the analysis comes from. MorphGNT is the
first source, but other taggers (for example Perseus's morphology service)
should be able to produce it.

## Overview

```json
{
  "format": "lemma-list",
  "format_version": 1,
  "text": {
    "title": "SBLGNT",
    "license": "CC BY 4.0",
    "url": "https://github.com/morphgnt/sblgnt"
  },
  "analysis": {
    "title": "MorphGNT: SBLGNT Edition",
    "version": "6.12",
    "license": "CC BY-SA 3.0",
    "url": "https://github.com/morphgnt/sblgnt"
  },
  "lemmas": [
    {
      "lemma": "λόγος",
      "lemma_beta": "lo/gos",
      "possibly_uppercase": false,
      "text": [
        {"form": "λόγος", "morph": [{"pos": "noun", "case": "nominative", "number": "singular", "gender": "masculine"}]},
        {"form": "λόγῳ", "morph": [{"pos": "noun", "case": "dative", "number": "singular", "gender": "masculine"}]},
        {"form": "λόγον", "morph": [{"pos": "noun", "case": "accusative", "number": "singular", "gender": "masculine"}]}
      ]
    }
  ]
}
```

## Top level

| Field | Type | Required | Meaning |
|---|---|---|---|
| `format` | string | yes | Always `"lemma-list"`. |
| `format_version` | integer | yes | `1` for this document. |
| `text` | [Provenance](#provenance) | yes | Where the Greek text comes from. |
| `analysis` | [Provenance](#provenance) | yes | Where the lemmas and morphology come from. |
| `lemmas` | array of [Lemma](#lemma) | yes | The lemmas, in order of first appearance in the text. |

### Provenance

| Field | Type | Required | Meaning |
|---|---|---|---|
| `title` | string | yes | Name of the text or dataset. |
| `version` | string | no | Version or edition. |
| `license` | string | yes | License, e.g. `"CC BY 4.0"`. |
| `url` | string | no | Where to get it. |

The text and the analysis are recorded separately because they can have
different sources and licenses. For MorphGNT the text is the SBLGNT (CC BY
4.0) and the lemmas and parsing are MorphGNT's (CC BY-SA 3.0).

## Lemma

One lemma. `lemma` is the unique key: no two records in a file have the same
`lemma`.

| Field | Type | Required | Meaning |
|---|---|---|---|
| `lemma` | string | yes | The dictionary form, in Unicode Greek (NFC), as the source gives it, but with any optional letter resolved (see below). |
| `lemma_beta` | string | yes | The lemma in lowercase Perseus Beta Code. See [Beta Code](#beta-code). |
| `possibly_uppercase` | boolean | yes | `true` if the lemma may be capitalized in a dictionary, e.g. a proper name. See [Uppercase](#uppercase). |
| `source_lemma` | string | no | The source's lemma, when it differs from `lemma`. Needed to join back to the source text. |
| `text` | array of [Form](#form) | yes | The forms of this lemma found in the text, in order of first appearance. Never empty. |

**Optional letters.** MorphGNT writes a movable final letter in parentheses,
as in `οὕτω(ς)` and `ἔξεστι(ν)`. In this format the lemma is the full form,
`οὕτως` and `ἔξεστιν`, which is the form LSJ uses for its headwords, and
`source_lemma` keeps the original.

**Distinct records, same `lemma_beta`.** `lemma` is compared exactly, so a
lemma the source writes both capitalized and lowercase gives two records with
the same `lemma_beta`, only one of them with `possibly_uppercase` set. This
is deliberate: the capital usually marks a different word. MorphGNT has 17
such pairs across the NT, e.g. `Στέφανος` (the name) and `στέφανος`
("crown"), `Ζηλωτής` (Simon's epithet) and `ζηλωτής`.

### Form

| Field | Type | Required | Meaning |
|---|---|---|---|
| `form` | string | yes | The word as written in the text, without surrounding punctuation, Unicode NFC. Elision marks are kept (`δι’`). Forms differing only in accent or capitalization are separate (`καὶ`, `Καὶ`, `καί`). |
| `morph` | array of [Morph](#morph) | yes | Every distinct analysis of this form as this lemma in the text. Never empty; no duplicates. |

`form` is unique within one lemma's `text`. The same form can appear under
several lemmas, e.g. when a source cannot decide between two lemmas.

`morph` is a list because one form can be analysed in several ways. In
MorphGNT `καὶ` is tagged both as a conjunction and as an adverb, and
`λέγει` could be 3rd singular active or 2nd singular middle/passive. A
source that analyses words in context (MorphGNT) lists the analyses it
actually used; a source that only lists the possible analyses of a form
(Perseus's morphology pages) lists all of them.

### Beta Code

`lemma_beta` is the lemma written as in the LSJ entry keys, except that it is
always lowercase and has no homograph number:

- Greek letters are lowercase Latin letters: α `a`, β `b`, γ `g`, δ `d`,
  ε `e`, ζ `z`, η `h`, θ `q`, ι `i`, κ `k`, λ `l`, μ `m`, ν `n`, ξ `c`,
  ο `o`, π `p`, ρ `r`, σ/ς `s`, τ `t`, υ `u`, φ `f`, χ `x`, ψ `y`, ω `w`,
  ϝ `v`.
- Diacritics follow their letter, in the order breathing `)` `(`, accent
  `/` `\` `=`, diaeresis `+`, iota subscript `|`. For example, `ᾧ` is
  `w(=|` and `ἀΐδιος` is `a)i/+dios`.
- There is no `*`. In LSJ's Beta Code a capital is written as `*`, then its
  diacritics, then the letter (`Ἰωάννης` is `*)iwa/nnhs`). Here the letter is
  written as a lowercase one instead, with its diacritics after it:
  `i)wa/nnhs`. Removing only the `*` would give `)iwa/nnhs`, which is wrong.
- There is no homograph number. LSJ distinguishes entries with the same
  spelling by a number (`ei)mi/1`, `ei)mi/2`); the lemma does not say which
  one is meant.

To find a word's LSJ entry, compare `lemma_beta` with each entry key after
removing the key's trailing homograph number and its vowel-length marks
(`^` and `_`). This can match several entries. If `possibly_uppercase` is
true, also try the capitalized key, as described next.

### Uppercase

`possibly_uppercase` is `true` when the source writes the lemma with a capital
letter. Usually that means a proper name: `Ἰωάννης`, `Ἰσραήλ`.

It says "possibly" because dictionaries disagree about capitals. LSJ has
`xristo/s` and `pe/tros` in lowercase but `*)abdhri/ths` capitalized, and it
lacks most biblical names altogether. So a lookup should try both forms:
`lemma_beta` as is, and its capitalized LSJ form, made by moving the first
letter's diacritics in front of it and adding `*` (`i)wa/nnhs` becomes
`*)iwa/nnhs`).

`lemma_beta` is always lowercase, so the capitalized form can only be rebuilt
when this flag is set.

### Morph

Every field is optional. A field is present only when it applies to the form
and the source gives it. A source that gives no morphology uses `{}`. Fields are never `null`.

| Field | Values |
|---|---|
| `pos` | `"noun"`, `"verb"`, `"adjective"`, `"adverb"`, `"article"`, `"pronoun"`, `"preposition"`, `"conjunction"`, `"particle"`, `"interjection"`, `"numeral"` |
| `pronoun_type` | Only with `"pronoun"`: `"personal"`, `"demonstrative"`, `"relative"`, `"interrogative"`, `"indefinite"`, `"interrogative_or_indefinite"`, `"reflexive"`, `"reciprocal"`, `"possessive"` |
| `person` | `1`, `2`, `3` (integers) |
| `tense` | `"present"`, `"imperfect"`, `"future"`, `"aorist"`, `"perfect"`, `"pluperfect"`, `"future_perfect"` |
| `voice` | `"active"`, `"middle"`, `"passive"`, `"middle_or_passive"` |
| `mood` | `"indicative"`, `"subjunctive"`, `"optative"`, `"imperative"`, `"infinitive"`, `"participle"` |
| `case` | `"nominative"`, `"genitive"`, `"dative"`, `"accusative"`, `"vocative"` |
| `number` | `"singular"`, `"dual"`, `"plural"` |
| `gender` | `"masculine"`, `"feminine"`, `"neuter"` |
| `degree` | `"comparative"`, `"superlative"` |

Values a source cannot tell apart get a combined value (`"middle_or_passive"`,
`"interrogative_or_indefinite"`) rather than a guess. Further values may be
added in later versions; consumers should accept values they don't know.

Typical combinations:

- Finite verb: `pos`, `person`, `tense`, `voice`, `mood`, `number`.
- Infinitive: `pos`, `tense`, `voice`, `mood`.
- Participle: `pos`, `tense`, `voice`, `mood`, `case`, `number`, `gender`.
- Noun, adjective, article, pronoun: `pos`, `case`, `number`, and `gender`
  if known; `degree` for comparatives and superlatives; `person` for
  personal pronouns where the source gives it.
- Adverb, preposition, conjunction, particle, interjection: usually `pos`
  only.

## Examples

A proper name, Ἰωάννης, from John:

```json
{
  "lemma": "Ἰωάννης",
  "lemma_beta": "i)wa/nnhs",
  "possibly_uppercase": true,
  "text": [
    {"form": "Ἰωάννης", "morph": [{"pos": "noun", "case": "nominative", "number": "singular", "gender": "masculine"}]},
    {"form": "Ἰωάννου", "morph": [{"pos": "noun", "case": "genitive", "number": "singular", "gender": "masculine"}]},
    {"form": "Ἰωάννην", "morph": [{"pos": "noun", "case": "accusative", "number": "singular", "gender": "masculine"}]}
  ]
}
```

A form with two analyses, καί, from John. MorphGNT tags `καὶ` as a
conjunction 731 times and as an adverb ("also, even") 64 times:

```json
{
  "lemma": "καί",
  "lemma_beta": "kai/",
  "possibly_uppercase": false,
  "text": [
    {"form": "καὶ", "morph": [{"pos": "conjunction"}, {"pos": "adverb"}]},
    {"form": "Καὶ", "morph": [{"pos": "conjunction"}]},
    {"form": "καί", "morph": [{"pos": "conjunction"}]}
  ]
}
```

A lemma with an optional letter:

```json
{
  "lemma": "οὕτως",
  "lemma_beta": "ou(/tws",
  "possibly_uppercase": false,
  "source_lemma": "οὕτω(ς)",
  "text": [
    {"form": "οὕτως", "morph": [{"pos": "adverb"}]},
    {"form": "Οὕτως", "morph": [{"pos": "adverb"}]}
  ]
}
```

## Converting MorphGNT

MorphGNT SBLGNT files have seven space-separated columns per word:

1. book, chapter, verse as `BBCCVV` (`040101` is John 1:1; book 04 is the
   fourth book, John)
2. part of speech
3. parsing code (8 characters)
4. text with punctuation
5. word without punctuation → `text[].form`
6. normalized word (not used)
7. lemma → `lemma`, `lemma_beta`, `possibly_uppercase`, `source_lemma`

Columns 2 and 3 give the morphology of that one occurrence; they become one
element of `text[].morph`. Column 1 is not used.

Part of speech (column 2):

| Code | `pos` | `pronoun_type` |
|---|---|---|
| `N-` | noun | |
| `V-` | verb | |
| `A-` | adjective | |
| `D-` | adverb | |
| `RA` | article | |
| `RP` | pronoun | personal |
| `RD` | pronoun | demonstrative |
| `RR` | pronoun | relative |
| `RI` | pronoun | interrogative_or_indefinite |
| `P-` | preposition | |
| `C-` | conjunction | |
| `X-` | particle | |
| `I-` | interjection | |

Parsing code (column 3), one character per field, `-` meaning not
applicable:

| Position | Field | Codes |
|---|---|---|
| 1 | `person` | `1` `2` `3` |
| 2 | `tense` | `P` present, `I` imperfect, `F` future, `A` aorist, `X` perfect, `Y` pluperfect |
| 3 | `voice` | `A` active, `M` middle, `P` passive |
| 4 | `mood` | `I` indicative, `D` imperative, `S` subjunctive, `O` optative, `N` infinitive, `P` participle |
| 5 | `case` | `N` nominative, `G` genitive, `D` dative, `A` accusative, `V` vocative |
| 6 | `number` | `S` singular, `P` plural |
| 7 | `gender` | `M` masculine, `F` feminine, `N` neuter |
| 8 | `degree` | `C` comparative, `S` superlative |

MorphGNT's README omits `V` (vocative) from the case codes, but the data uses
it (668 words).

## Producing a key list for `extract_lsj_entries`

The `lemma_beta` values, plus the capitalized form of each one marked
`possibly_uppercase`, make the key list for `extract_lsj_entries --keys`.
Until that tool can ignore homograph numbers and length marks, keys such as
`ei)mi/` will not match LSJ's `ei)mi/1`.
