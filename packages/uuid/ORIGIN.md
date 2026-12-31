# Origin of the `uuid` package

## Source

- Crate: `uuid` 1.30.0 (crates.io), "A library to generate and parse UUIDs."
- Repository: <https://github.com/uuid-rs/uuid>, commit `168eb39ed1e20b7d5c45c2e1ee4570015d6e11ca` (from the crate's `.cargo_vcs_info.json`).
- Files read: `src/parser.rs`, `src/fmt.rs`, and of `src/lib.rs` and `src/builder.rs` the version, the variant and `from_random_bytes`.
- Licence of the origin: `Apache-2.0 OR MIT`. The texts are kept unchanged in [`LICENSE-APACHE-origin`](LICENSE-APACHE-origin) and [`LICENSE-MIT-origin`](LICENSE-MIT-origin). The port itself is under the repository's MIT licence.

## What was ported

| Origin (Rust) | Port (BMB, `src/uuid.bmb`) |
| --- | --- |
| `Uuid::parse_str` | `read`; `read_as` for one form |
| `Simple`, `Hyphenated`, `Braced`, `Urn` with `{:x}` and `{:X}` | `write`, with a `Form` |
| `get_version_num`, `get_variant` | `version`, `variant` |
| `Builder::from_random_bytes` | `from_random_bytes` |

## Contracts

- `read` gives an identifier exactly when the text is one of the four forms (`formed`, `one_form`), and it is the one that the text says (`says`): where each byte's two digits stand (`place`) and what they are worth.
- `write` gives a text that says the identifier in the form, so reading it gives the same identifier (`one`: a text says one only). That the digits are small or capital as asked is not promised, only tested.
- `version` and `variant` are the first bits of bytes 6 and 8. `from_random_bytes` sets those six bits and keeps the other 122.

Every function has a contract with an `ensures`.

**Proof cost** (the compiler of 2026-12-31, Z3 4.15.4): 21 definitions, 152 obligations, total rlimit 2,777,033, the largest single query 162,467.

**Wrong versions.** Of the 507 one-place changes `bmb mutate` makes, 268 give another answer or end the program on the tests below, and the proof refuses 267. The one that it takes writes capital digits for small ones, which is not promised, only tested. 234 do not build, and the other 5 give the same answers (2 of them are refused).

## What was changed, and why

- `read` does not say why it refuses a text; the origin's error names the place of the first odd character or group.
- The digits are looked up in a table as they are read; the origin gathers all 32 first and works them out without a branch.

## What was left out

Making identifiers from the time, a name or a source of random numbers (versions 1 and 3 to 8, but for the bits of version 4), the fields, the order of bytes of Microsoft's GUIDs, and the named `Version`.

## Speed

A whole program over 300,000 lines, less what it takes to find the lines; nanoseconds for each, best of 25 runs, measured twice.

| | origin reads | this package reads | origin writes | this package writes |
| --- | --- | --- | --- | --- |
| in five groups with hyphens | 20 to 22 | 42 to 46 | 23 to 65 | 94 to 95 |

## Tests

`gotgan test` builds `tests/driver.bmb` with the package and runs 73 cases with 722 lines: the texts of the origin's own tests of its parser, 600 at random in the eight ways to write one, half of them with a byte changed, and every ASCII character in the place of a digit. Of each line that is an identifier the program writes the version, the variant, the eight texts and the version 4 identifier of the same bytes. The expected output was computed by the origin crate (`tests/reference/`, a Cargo program depending on `uuid = "=1.30.0"`).
