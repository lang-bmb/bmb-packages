# Origin of the `unicode_ident` package

## Source

- Crate: `unicode-ident` 1.0.27 (crates.io), "Determine whether characters have the XID_Start or XID_Continue properties according to Unicode Standard Annex #31".
- Repository: <https://github.com/dtolnay/unicode-ident>, commit `c1ac3afb721f3cea6527bc2255340a04d0de3ca0` (from the crate's `.cargo_vcs_info.json`).
- Files read: `src/lib.rs`, `src/tables.rs`.
- Licence of the origin: `(MIT OR Apache-2.0) AND Unicode-3.0`. The MIT text is kept unchanged in [`LICENSE-MIT-origin`](LICENSE-MIT-origin). The table of characters comes from the Unicode Character Database, whose licence is kept in [`LICENSE-UNICODE-origin`](LICENSE-UNICODE-origin). The port itself is under the repository's MIT licence.

## What was ported

| Origin (Rust) | Port (BMB, `src/unicode_ident.bmb`) |
| --- | --- |
| `is_xid_start` | `is_xid_start` |
| `is_xid_continue` | `is_xid_continue` |
| `UNICODE_VERSION` | 18.0.0, in the summary of the unit |

## Contracts

- `is_xid_start(c)` is `starts(c)`: `c` lies in one of the 702 parts of the table `START`, each given by its first character and the first one after it (`among`). `is_xid_continue(c)` is `continues(c)`, with the 821 parts of `CONTINUE`.
- The tables are proved to be in order (`sorted`), which is what makes the search right: a character for which the answer is no lies in none of the parts.

That the tables are those of Unicode is not proved. It is asked of the origin for every character (see Tests).

A program that calls these functions does not carry the tables into its proof: it sees `starts` by name, and `#[uses(in_start)]` shows the table to a proof that needs it.

**Proof cost** (the compiler of 2027-01-01, Z3 4.15.4): 43 definitions, 97 obligations, total rlimit 20,245,778, the largest single query 560,777. A table of 1,642 numbers is not proved to be in order in one step: each hundred is a lemma of its own (`goes_on_0` and the others).

## What was changed, and why

- **The table is one that can be read.** The origin keeps a bit for every character in pieces that are shared between the two questions, which is small and fast. What it says can only be found by running it. Here the contract names a list of parts that a reader can compare with the Unicode data, and the search is proved against it.

**What the proof refuses.** Of 30 programs made by one wrong edit each, drawn at random, the proof refuses 29. The one left splits the search at a third instead of a half and gives the same answers.

## Speed

One question, in nanoseconds, over 200,000 characters drawn at random, least of nine runs.

| Text | origin | this package | ratio |
| --- | --- | --- | --- |
| letters, digits and marks of ASCII | 0.9 | 4.8 | 5.3 |
| Hangul, Han, Latin, Greek and Cyrillic letters | 5.3 | 13.7 | 2.6 |

An ASCII character is answered by a few comparisons, any other by a search of eleven steps. The origin reads one bit.

## Tests

`gotgan test` builds `tests/driver.bmb` with the package and asks both questions for each of the 1,112,064 characters. The expected answers in `tests/reference.txt` were written by the origin crate (`tests/reference/`, a Cargo program depending on `unicode-ident = "=1.0.27"`).
