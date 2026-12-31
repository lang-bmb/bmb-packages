# Origin of the `form_urlencoded` package

## Source

- Crate: `form_urlencoded` 1.2.2 (crates.io), "Parser and serializer for the application/x-www-form-urlencoded syntax, as used by HTML forms."
- Repository: <https://github.com/servo/rust-url>, directory `form_urlencoded`, commit `91377f48bf35011d042aa5abef9e7f2a0a625aaa` (from the crate's `.cargo_vcs_info.json`).
- File read: `src/lib.rs`.
- Licence of the origin: `MIT OR Apache-2.0`. The texts are kept unchanged in [`LICENSE-MIT-origin`](LICENSE-MIT-origin) and [`LICENSE-APACHE-origin`](LICENSE-APACHE-origin). The port itself is under the repository's MIT licence.

## What was ported

| Origin (Rust) | Port (BMB, `src/form_urlencoded.bmb`) |
| --- | --- |
| `parse` | `parse`: a list of `Field`, whose name and value are bytes |
| `byte_serialize` | `push_escaped` |
| `Serializer::append_pair`, `append_key_only` | `append`, `append_name` |
| `Serializer::extend_pairs` and `finish` | `write` |
| the text made of the bytes (`decode_utf8_lossy`) | `std::utf8::from_utf8_lossy`, called by the user of the package |

## Contracts

- `parse` gives exactly the fields that the text says (`read`): the parts between `&`, without the empty ones, each a name up to the first `=` and a value after it, in which `+` is a space, `%` and two hexadecimal digits are a byte, and any other byte is itself.
- `write` gives the fields with `&` between them (`written`), each the escape of its name, `=` and the escape of its value. `append` adds one field to a text and leaves what was there.
- Reading what was written gives the same fields, whatever bytes they hold (`back`; `round_trip` runs both).

Every function has a contract with an `ensures`.

**Proof cost** (the compiler of 2026-12-31, Z3 4.15.4): 58 functions, specification functions and lemmas, 518 obligations, total rlimit 3,723,965, the largest single query 51,354.

**Wrong versions.** `bmb mutate` makes 111 one-place changes of the functions here. 108 give another answer or end the program on the tests below, and the proof refuses every one. It refuses the other 3, which give the same answers, too.

## What was changed, and why

- **Names and values are bytes.** The origin makes text of them at once and puts U+FFFD where they are not UTF-8, so what was there can no longer be told. Here the bytes come out as they were written, and `std::utf8::from_utf8_lossy`, which was added to the standard library for this, makes the same text of them.
- `parse` gives a list, not an iterator.

There is no other difference: 400,000 texts and 400,000 lists of names and values, made at random from the parts that matter, are read and written alike.

## What was left out

`encoding_override`, `clear`, `for_suffix` and the other targets than a `String`.

## Speed

One text of 40 or 20 names and values read or written 20,000 times; nanoseconds for each name with its value, best of 9 runs.

| | origin | this package |
| --- | --- | --- |
| read `name7=value+number%207` and make text of it | 188 | 175 |
| read `k7=%EA%B0%80%EB%82%98%EB%8B%A4+%F0%9F%98%80` and make text of it | 223 | 214 |
| the same two, as bytes | - | 121 and 145 |
| write the first | 64 | 47 |
| write the second | 84 | 55 |

## Tests

`gotgan test` builds `tests/driver.bmb` with the package and runs 119 cases of up to 50 lines each, 5,896 lines in all: every byte alone, as a value and escaped, and texts and lists of fields at random. The expected output was computed by the origin crate (`tests/reference/`, a Cargo program depending on `form_urlencoded = "=1.2.2"`).
