# Origin of the `unicode_category` package

## Source

- Crate: `unicode-general-category` 1.1.0 (Rust), "Fast lookup of the Unicode General Category property for char".
- Repository: <https://github.com/yeslogic/unicode-general-category>, read as published on crates.io.
- Files read: `src/lib.rs`, `src/category.rs`.
- Licence of the origin: Apache-2.0, kept unchanged in [`LICENSE-Apache-2.0-origin`](LICENSE-Apache-2.0-origin). The port itself is under the repository's MIT licence. The table says what the Unicode Character Database 16.0 says.

## What was ported

| Origin (Rust) | Port (BMB) |
| --- | --- |
| `get_general_category(c)` | `unicode_category::get(c)` |
| `GeneralCategory::abbreviation` | `unicode_category::abbreviation(kind)` |
| `GeneralCategory`, an enum | the number of the category among the abbreviations in the order of the alphabet: 0 is `Cc`, 29 `Zs` |
| none | `unicode_category::named(name)` and `ranges(want)`: the characters of `Lu`, or of all of `L`, as ranges |

## Contracts

- **`get(c)`** gives the category of the row that holds c, and the number of that row (`is_kind`): c is not before the row's first code point and is before the next row's.
- **`ranges(want)`** gives the code points of the categories that are asked for. Each range is a run of rows that are all asked for, from the first code point of its first row to the last one of its last (`only_runs`), every row that is asked for stands in one (`all_in`), and there are no more ranges than runs (`runs`).

That the rows are those of Unicode is not a thing to prove but to compare, see below. These functions have a contract without an `ensures`: `unicode_category::abbreviation`, `unicode_category::named`.

**Proof cost** (the compiler of 2027-01-01, Z3 4.15.4): 11 definitions, 79 obligations, total rlimit 12,697,471, the largest single query 746,116.

**What the proof refuses.** Of 40 programs made by one wrong edit each in the two units (`tools/mutants`), drawn at random, most of them in the table, the proof refuses 38 and the stored cases find the other 2.

**How the table stays out of the proofs.** A table of 4,099 rows is in every question to the solver that opens its definition, and a loop over it was not proved within the limit. The functions that read it say `is_kind(r, i)` and not `r == KINDS[i]`: what opens that name finds another name, and the table is opened only where a proof asks for it. The loop of `ranges` then costs 284,844.

## What was changed, and why

- **The table** is two lists, where each row begins and its category, 4,099 rows searched by halves. The origin has a trie of 210 kB of source, which answers in two steps. Here the source is 42 kB, and a contract can say what a row means.
- **The surrogates** have the category `Cs`. The origin takes a `char`, which is none of them.

## Speed

The category of all 1,114,112 code points, written out: 0.06 seconds.

## Tests

`gotgan test` builds `tests/driver.bmb` with the package and asks for the categories around 60 borders of the table, for the ranges of every name, and for the SHA-256 of all categories one after the other (`tests/cases.txt`).

`echo all | driver` writes the category of every code point. It is byte for byte what `tests/reference` writes, which asks the origin. `tests/reference/table.py` makes the cases of that, and the table as Rust source, from which `rust2bmb --tables` writes the unit (`tools/rust2bmb/README.md`).
