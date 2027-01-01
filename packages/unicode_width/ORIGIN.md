# Origin of the `unicode_width` package

## Source

- Crate: `unicode-width` 0.2.3 (Rust), "Determine displayed width of `char` and `str` types according to Unicode Standard Annex #11 rules".
- Repository: <https://github.com/unicode-rs/unicode-width>, read as published on crates.io.
- Files read: `src/lib.rs`, `src/lookup.rs`, `src/props.rs`, `src/width_info.rs`, `src/gen/*.rs` (but for the test tables), `tests/tests.rs` (in parts).
- Licence of the origin: MIT or Apache-2.0; taken under MIT, kept unchanged in [`LICENSE-MIT-origin`](LICENSE-MIT-origin). The port itself is under the repository's MIT licence.

## What was ported

| Origin (Rust) | Port (BMB) |
| --- | --- |
| `UnicodeWidthChar::width`, `width_cjk` | `unicode_width::of(c, east)` |
| `UnicodeWidthStr::width`, `width_cjk` | `unicode_width::width(s, east)` |
| `width_in_generic`, a letter and the state of the text behind it | `unicode_width_step::step`, and `joined` for the ligatures |
| `WidthInfo`, 16 bits | `State`: the number of the ligature, and a field for each of the three selectors |
| three stages of tables, four lists and two functions of ranges | `unicode_width_classes` (which of 39 classes a code point has) and `unicode_width_facts` (what is so of a class) |

The rules for which letters run together are in the documentation of the origin.

## Contracts

- **`width(s, east)`** is at most three columns for each byte of the text, and the sum never goes below nothing. Some letters take a column back (a flag of two regional indicators behind a joiner, a Khmer sign, the joiner of Tifinagh): `step` promises that a letter takes back no more than the text behind it has (`owed`). The origin adds with `wrapping_add_signed`.
- **`of(c, east)`** is None exactly for the control characters, and at most 3.

Which width a letter or a ligature has is not in the contracts. It is compared, see below. `unicode_width_step::has` is the one function that has a contract without an `ensures`.

**Proof cost** (the compiler of 2027-01-01, Z3 4.15.4): 22 definitions, 203 obligations, total rlimit 7,322,886, the largest single query 607,876. With the origin's bits in one number two small functions were not proved within the limit of 5,000,000 (that `n | 1024` and `n & !bit` leave `owed` as it is); with a field for each selector the unit costs less than a tenth of that.

**What the proof refuses.** Of 40 programs made by one wrong edit each in `unicode_width_step` (`tools/mutants`) the proof refuses 2, the stored cases find 34 more, and 4 give the same answers. Here the comparison does the work, not the contract.

## What was changed, and why

- **The tables.** `tests/reference/table.py` asks the origin's functions, the private ones too, what they say of every code point, and finds 39 different answers. `rust2bmb --tables` writes the two units from that: 24 kB of source in place of 82.
- **Two rules are left out**, those of `VS16_ZWJ_EMOJI_PRESENTATION` and `VS16_KEYCAP_ZWJ_EMOJI_PRESENTATION`: at their place the selector is always taken off already, so that the origin never comes to them.
- **The text is any row of bytes.** Where no character of UTF-8 stands, one byte counts as U+FFFD.
- **Surrogates** have the width of U+FFFD. The origin takes a `char`, which is none of them.

## Speed

Two texts, both widths, one machine, user seconds, here and with the origin: 16 MB of English text 0.085 and 0.056; 9 MB of Korean, Japanese and emoji 0.131 and 0.068. Here a letter beyond ASCII is found by halves among 2,000 rows; the origin looks it up in three steps.

## Tests

`gotgan test` asks for 5,000 texts (`tests/cases.txt`, with the origin's answers) and for the widths of every code point, by their SHA-256.

`tests/reference/random_.py` writes those texts, and gives others to `tests/driver.bmb` and to the origin (`tests/reference`). Six in ten are rows of letters that a rule is about, some with a letter changed, put in, or one beyond the end of its range; the others are drawn from the letters that the rules name and from every class of the table. Of 600,000 texts no answer differs, in neither way of counting. Texts drawn only letter by letter were not enough: the tests stored from those did not notice when the rules for flags were wrong, which `tools/mutants` showed.
