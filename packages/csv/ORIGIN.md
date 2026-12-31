# Origin of the `csv` package

## Source

- Crate: `csv-core` 0.1.13 (crates.io), "Bare bones CSV parsing with no_std support", which the crate `csv` is built on.
- Repository: <https://github.com/BurntSushi/rust-csv>, commit `a0a3c9e4b493c216fb6d8284c9ac918444ba67f3` (from the crate's `.cargo_vcs_info.json`).
- Files read: `src/lib.rs`, `src/reader.rs`, `src/writer.rs`.
- Licence of the origin: `Unlicense OR MIT`. The texts are kept unchanged in [`UNLICENSE-origin`](UNLICENSE-origin) and [`LICENSE-MIT-origin`](LICENSE-MIT-origin). The port itself is under the repository's MIT licence.

## What was ported

| Origin (Rust) | Port (BMB, `src/csv.bmb`) |
| --- | --- |
| `NfaState` and `Reader::transition_nfa` | `At` and the specification `next`, with what a byte does: `copies`, `ends`, `breaks` |
| `Reader::read_record`, over all records | `read`, a whole text to a `Table`; `read_all` does not pass over a mark of UTF-8 |
| `Writer::field`, `delimiter`, `terminator`, `finish` | `write`, a whole `Table` to a text |

A `Table` keeps the bytes of all fields one after another, where each field ends, and how many fields there are up to the end of each row. `empty`, `push_field` and `end_row` build one, and `field` gives the bytes of a field.

## Contracts

- `read` gives the table that the text tells (`tells`), and every text tells one. What a text says (`says`) is the origin's state machine, byte by byte: which bytes belong to a field, which end one and which end a row.
- `write` gives a text that tells the table; that quotes are only where they must be is not promised.
- `one`: a text tells one table only. So `read` gives back, field by field, what `write` wrote.
- `end_row` ends one row with the fields that came since the last, and none when none came.
- `read` gives a table that can be written (`sound`), and so do `empty` and `end_row`.

**Proof cost** (the compiler of 2026-12-31, Z3 4.15.4): 43 definitions, 450 obligations, total rlimit 4,779,805, the largest single query 327,190.

**Wrong versions.** Of the 162 one-place changes `bmb mutate` makes, 151 give a wrong table, a text of another table, or end the program on the tests below, and the proof refuses every one. 3 are proved and write quotes where none are needed: that `write` uses them only where it must is not promised, only tested. The other 8 give the same answers and are refused.

## What was changed, and why

- **A table whose first field begins with the mark of UTF-8** (the bytes EF BB BF) is written with that field in quotes. The origin writes it as it is, and its reader then takes the mark away. The contract of `write` does not hold for the origin's text; `tests/cases.txt` has the case.
- **The delimiter is ASCII**, and not a quote or an end of a line (`delimits`). The origin takes any byte.
- **The state machine is not compiled to a table.** The origin computes one from its settings; here the settings are fixed and the program asks in the order of the states.
- The origin works on buffers of the caller and stops when one is full; here a whole text is read into vectors.

## What was left out

Other quotes, escapes, terminators and comments than those the origin starts with, writing every field in quotes, headers, and turning fields into numbers.

## Speed

A whole program that reads 200,000 rows, less what it takes to take the text in, and the same for writing them again; megabytes of text a second, best of nine runs. The origin's side keeps the rows as the crate `csv` does, in one buffer.

| Text | origin reads | this package reads | origin writes | this package writes |
| --- | --- | --- | --- | --- |
| 10 MB of numbers, 8 a row | 440 | 263 | 281 | 441 |
| 13 MB, half of the fields in quotes | 321 | 243 | 306 | 391 |

## Tests

`gotgan test` builds `tests/driver.bmb` with the package and runs 602 cases: a text, the fields and rows read in it, and the text written from them again. `tests/reference.txt` has 601: the 46 texts of the origin's own tests of its reader that use the settings it starts from, every text of one to three bytes of `a`, the delimiter, the quote and the two line ends, and 400 longer ones at random with three delimiters. The expected output was computed by the origin crate (`tests/reference/`, a Cargo program depending on `csv-core = "=0.1.13"`). `tests/cases.txt` has the one case where the origin does otherwise.
