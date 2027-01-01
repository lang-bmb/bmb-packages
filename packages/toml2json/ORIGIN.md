# Origin of the `toml2json` package

## Source

- Program: `examples/toml2json.rs` of the crate `toml` 1.2.3+spec-1.1.0 (crates.io), and the crate `serde_json` for the form of its output.
- Repository: <https://github.com/toml-rs/toml>, commit `23bd8f1290ba88362568a322c21725986a67d37e`, `crates/toml`.
- Licence of the origin: MIT or Apache-2.0; the MIT text is kept unchanged in [`LICENSE-MIT-origin`](LICENSE-MIT-origin). `tests/reference.txt` holds texts of toml-test, whose licence is [`LICENSE-MIT-toml-test`](LICENSE-MIT-toml-test). The port itself is under the repository's MIT licence.

## What it is

```text
toml2json [-c] [-t] [FILE]
```

It writes the TOML text of `FILE`, or of standard input, as JSON. `-c` leaves out the white space. `-t` writes each value with its type, `{"type": "integer", "value": "1"}`, which is what the test suite toml-test asks of a decoder. It ends with 1 when the text is not read or has no JSON, and with 2 when the command is wrong; the reason is on standard error.

It is made of two packages, `toml` and `lexopt`, and the JSON strings and the integers of the standard library.

## What is proved

Every index, every sum and every call is within its bounds, whatever the text and the arguments are, and every loop ends. So the program stops before its end only for want of memory. It goes through the tables without calling itself, so no depth of tables uses up its stack. What it gives out is JSON (`converted`, by the grammar of `std::json`). That is not proved of the writing: the program reads what it wrote once more before it gives it out, and would say that it is at fault rather than give out anything else. None of the texts below makes it say so, and the time it takes is not seen beside the rest. A text is refused as no UTF-8, as no TOML or for its names only when it is so. What the JSON says has no contract: that is tested against toml-test and the origin.

These functions have a contract without an `ensures`, since they only put together text that the program itself writes, or read its own options: `toml2json::bracket`, `toml2json::close`, `toml2json::date`, `toml2json::date_kind`, `toml2json::either`, `toml2json::line`, `toml2json::message`, `toml2json::name`, `toml2json::plain`, `toml2json::text`, `toml2json_args::file`, `toml2json_args::known`, `toml2json_args::letters`, `toml2json_args::read`, `main::input`, `main::main`, `main::tell`.

**Proof cost** (the compiler of 2027-01-01, Z3 4.15.4): 21 definitions, 94 obligations, total rlimit 739,230, the largest single query 41,303.

**What the proof refuses.** Of the 193 programs that one wrong edit makes of `toml2json` and its options, the proof refuses 74 and the tests all 105 others that answer wrongly; 14 are the same program. So a contract of this kind keeps the form of what is written and not its values.

## Differences from the origin

- The tables and names are in the order in which the text first names them. The origin sorts them, or with its feature `preserve_order` has them in the order of the text, but puts a table last when its own head comes after that of a table in it.
- A number with a fraction or an exponent keeps its digits, without `_` and a `+` at its front. The origin reads it as an `f64` and writes the shortest digits for that, and refuses one that is too large for an `f64`. So does a date keep the zeros at the end of its seconds, and more than nine digits.
- `inf` and `nan` have no JSON without `-t`, and the program says so. The origin's example stops with a panic.
- The options `-c`, `-t` and `-h` are new.
- A text of the two kinds that the origin takes and TOML does not allow is refused, see the package `toml`.

There is no other difference. All 712 texts that toml-test has for TOML 1.1 get the answer that it asks for, 209 of them byte for byte what the origin writes, and 90,000 texts drawn at random have the same values.

## Tests

`gotgan test` builds `tests/driver.bmb` with the package and runs 235 cases: 26 written by hand, and 209 texts of toml-test with the output of the origin (`tests/reference`, a Cargo project that is not part of the package).
