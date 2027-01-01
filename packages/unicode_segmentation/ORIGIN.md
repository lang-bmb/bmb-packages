# Origin of the `unicode_segmentation` package

## Source

- Crate: `unicode-segmentation` 1.14.0 (Rust), "Grapheme Cluster, Word and Sentence boundaries according to Unicode Standard Annex #29 rules".
- Repository: <https://github.com/unicode-rs/unicode-segmentation>, read as published on crates.io.
- Files read: `src/lib.rs`, `src/grapheme.rs`, `src/word.rs` (in parts), `src/tables.rs`, `tests/testdata/mod.rs`.
- The rules are those of [Unicode Standard Annex 29](https://www.unicode.org/reports/tr29/), revision 49, for Unicode 18.0.
- Licence of the origin: MIT or Apache-2.0; taken under MIT, kept unchanged in [`LICENSE-MIT-origin`](LICENSE-MIT-origin). The port itself is under the repository's MIT licence.

## What was ported

| Origin (Rust) | Port (BMB) |
| --- | --- |
| `s.graphemes(true)`, `grapheme_indices` | `unicode_segmentation::graphemes(s)`: where each cluster ends; `unicode_segmentation_grapheme::end(s, i)` for the one that starts at i |
| `s.split_word_bounds()`, `split_word_bound_indices` | `unicode_segmentation::words(s)`, `unicode_segmentation_word::end(s, i)` |
| `s.unicode_words()` | the pieces of `words` for which `unicode_segmentation::is_word(s, a, b)` holds |
| the tables | `unicode_segmentation_grapheme_table`, `_word_table`, `_letter_table` |

Left out: the legacy clusters (`graphemes(false)`), sentences, walking from the end, and `GraphemeCursor`, which asks for a text in parts.

## Contracts

- **`unicode_segmentation_grapheme::end(s, i)`** is `ends(s, i)`: from the letter at i on, the first place where `joined` does not hold. `joined` is rules GB3 to GB13, said of the kinds of the letters before and after the place and of what stands further before it: a linker (GB9c), a picture (GB11), an odd number of regional indicators (GB12).
- **`unicode_segmentation_word::end(s, i)`** is the same for the rules WB3 to WB16. WB4, which passes over some letters, is in the state (`from`), and the rules that look ahead ask `ahead` for the next letter that is not passed over.
- **`graphemes(s)`** and **`words(s)`** give for every k the end of the piece that starts where the one before it ends (`are_graphemes`, `are_words`). The ends rise, and the last is the length of the text: the pieces put together are the text, and none is empty.
- **`is_word(s, a, b)`** holds exactly when a letter that starts in a..b is alphabetic or a number (`holds_letter`).

The text is any row of bytes. Where no character of UTF-8 starts, one byte counts as U+FFFD; the origin takes only well-formed text.

That a piece may be looked at by itself, without what stands before it, is how the rules are put here; that this gives the boundaries of the annex is not proved but compared, see below. So is what the tables say.

**Proof cost** (the compiler of 2027-01-01, Z3 4.15.4): 46 definitions, 205 obligations, total rlimit 20,768,765, the largest single query 630,376. Most of it are the small functions that read the tables.

**What the proof refuses.** Of 80 programs made by one wrong edit each in `unicode_segmentation_word` and `unicode_segmentation_grapheme` (`tools/mutants`) the proof refuses all 80.

## The tables

`rust2bmb --tables` writes the three units from the origin's `src/tables.rs`, with the functions that read them and their contracts; nothing in them is edited:

```
rust2bmb --tables -o src TABLES.rs unicode_segmentation_grapheme_table=grapheme_cat_table:GC_Any unicode_segmentation_word_table=word_cat_table:WC_Any unicode_segmentation_letter_table=N_table+Alphabetic_table
```

The origin has a further table for the emoji of WB3c; it has the same 2,830 code points as the kind `GC_Extended_Pictographic` of the first one, which is asked instead.

## Speed

Texts of 16 MB and 9 MB, all ends written, one machine, user seconds, here and with the origin: English text, clusters 1.18 and 1.09, words 0.69 and 0.72; Korean, Japanese, emoji, clusters 0.28 and 0.31, words 0.21 and 0.26.

## Tests

`gotgan test` asks for the pieces of the 2,797 texts of Unicode's own test data, as the origin carries them (`tests/reference/cases.py` writes `tests/cases.txt`), and of four more for `is_word`. All are as the data says.

`tests/reference/random_.py` draws texts of 1 to 14 letters kind by kind from the tables and gives them to `tests/driver.bmb` and to the origin (`tests/reference`): 500,000 texts, for clusters and for words with `is_word`, no answer differs.
