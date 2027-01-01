# Origin of the `unicode_normalization` package

## Source

- Crate: `unicode-normalization` 0.1.26 (Rust), "functions for normalization of Unicode strings, including Canonical and Compatible Decomposition and Recomposition, as described in Unicode Standard Annex #15".
- Repository: <https://github.com/unicode-rs/unicode-normalization>, read as published on crates.io.
- Files read: `src/lib.rs`, `src/normalize.rs`, `src/decompose.rs`, `src/recompose.rs`, `src/lookups.rs`.
- The forms are those of [Unicode Standard Annex 15](https://www.unicode.org/reports/tr15/), for Unicode 18.0.
- Licence of the origin: MIT or Apache-2.0; taken under MIT, kept unchanged in [`LICENSE-MIT-origin`](LICENSE-MIT-origin). The port itself is under the repository's MIT licence.

## What was ported

| Origin (Rust) | Port (BMB) |
| --- | --- |
| `s.nfc()`, `s.nfd()`, `s.nfkc()`, `s.nfkd()` collected into a `String` | `unicode_normalization::nfc(s)`, `nfd(s)`, `nfkc(s)`, `nfkd(s)` |
| `decompose_canonical`, `decompose_compatible` | `unicode_normalization_split::split(&mut v, c, compatible)` |
| `compose(a, b)` | `unicode_normalization_join::pair(a, b)` |
| `canonical_combining_class(c)` | `unicode_normalization_order::class_of(c)` |
| the sort of pending marks in `Decompositions` | `unicode_normalization_order::in_order` |
| `Recompositions` | `unicode_normalization_join::join` |

Left out: the quick checks (`is_nfc`, ..), the stream-safe form, the variants for CJK compatibility letters, and the iterators: a form is made as a whole.

## Contracts

- **`split`** puts behind v exactly the letters `part(c, compatible, 0..parts(c, compatible))` and leaves what was there: two or three by arithmetic for a Hangul syllable, those of the table, or c itself.
- **`order(v)`** gives the letters of v, each once, by the key `key(v, k)` (how many letters of class 0 stand up to k, then the class of k), and those of one key as they came: the canonical ordering algorithm said as a stable sort, so that no mark passes a letter of class 0.
- **`in_order`** keeps the number of letters, and a text that is in order as it is.
- **`join(v)`** is `is_joined(r, v)`: `walk` goes over the letters and says which go into the last letter of class 0 (`goes_in`, the rule of blocked marks) and where the others are written; every mark that stays is in its place, and every letter of class 0 is there with all that went into it.
- **`pair(a, b)`** is the one letter that a and b make (`made`), or none when they make none (`makes`). `hangul_again` proves that the parts of each of the 11,172 Hangul syllables make that syllable again.
- **`nfc`** and the three others give an ASCII text back as it is.

`apart`, which reads UTF-8 and calls `split` for each character, and `written`, which writes the letters as UTF-8, have no contract. So that a form is what `join`, `in_order` and `split` say together is not stated. What the tables say, that a form of a form is the same again, and the ranges of `is_plain`, which spare a look at the table, are compared, see below.

**Proof cost** (the compiler of 2027-01-01, Z3 4.15.4): 38 definitions, 251 obligations, total rlimit 24,202,071, the largest single query 702,132.

**What the proof refuses.** Of 75 programs made by one wrong edit each in `unicode_normalization_split`, `_order` and `_join` (`tools/mutants`, 25 each) the proof refuses 74; the other gives the same answers (`settled` starts from a class that it never reads).

## The tables

The origin keeps its tables as perfect hashes. `tests/reference` asks its public functions about every code point instead and writes what they say as Rust tables (input `tables`); `rust2bmb --tables` makes the four units from them, with the functions that read them and their contracts. Nothing in them is edited:

```
printf tables | reference > TABLES.rs
rust2bmb --tables -o src TABLES.rs unicode_normalization_classes=CLASSES:0 unicode_normalization_parts=PARTS:by_key unicode_normalization_letters=LETTERS unicode_normalization_pairs=PAIRS:by_key
```

## Speed

Texts of 4 MB, all four forms written, one machine, user seconds, here and with the origin: English 0.01 and 0.22, French 0.20 and 0.27, Korean 0.17 and 0.22, Korean already taken apart 0.17 and 0.12.

## Tests

`gotgan test` asks for the forms of every code point, by their SHA-256, and of 860 texts from Unicode's `NormalizationTest-18.0.0.txt`.

`tests/reference/compare.py` takes that whole file and the origin: the 100,855 texts of the file, every code point, and 500,000 random texts of pairs that compose with marks between them, rows of up to 24 marks, and parts of Hangul syllables. No form differs.
