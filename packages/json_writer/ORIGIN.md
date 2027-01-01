# Origin of the `json_writer` package

## Source

- Crate: `json-writer` 0.4.0 (crates.io), a writer of JSON with no tree of the values in memory.
- Repository: <https://github.com/zotta/json-writer-rs>, commit `f45e2f25cede0e06be76a94f6e45608780a835d4` (from the crate's `.cargo_vcs_info.json`).
- Files read: `src/lib.rs`.
- Licence of the origin: the Unlicense (public domain), kept unchanged in [`LICENSE-UNLICENSE-origin`](LICENSE-UNLICENSE-origin). The port itself is under the repository's MIT licence.

## What was ported

| Origin (Rust) | Port (BMB) |
| --- | --- |
| `JSONWriter for String`, `PrettyJSONWriter::new` | `json_writer::new(false)`, `json_writer::new(true)` |
| `JSONObjectWriter::new`, `object` | `json_writer::begin_object` |
| `JSONArrayWriter::new`, `array` | `json_writer::begin_array` |
| `end`, and the drop of either writer | `json_writer::end` |
| `write_key`, and the key of `value` | `json_writer::key`, `json_writer::lossy_key` |
| `value` of a string, an integer, a `bool`, `Null` | `json_writer::string` and `lossy`, `int`, `boolean`, `null` |
| `json_fragment`, for a number | `json_writer::number` |
| the `String` that was written to | `json_writer::finish` |

The origin has a writer for each array and object, which borrows the one it stands in. Here there is one `Writer`, which keeps the kinds of what is open.

## Contracts

- **What is written is JSON** (`finish`): `std::json::text_is`, the grammar that `std::json::is_json` and `std::json::parse` keep. Nothing is read again for it: the invariant of `Writer` (`sound`) says that the text so far is read to its end by that grammar, with the arrays and objects of `open` still open, and each function keeps it.
- **The order of the calls** is asked of the caller: a value where one may come (`takes_value`), a name where one may come (`takes_key`), an end where something is open and its last name has its value (`takes_end`), and `finish` when one value is whole. A program that writes a value without a name, two values, or too few ends is refused. `can_value`, `can_key` and `can_end` answer the same when the program runs, for a caller who cannot prove it.
- **What was written stays** (`same`, `begun`, `ended`): each function only adds to the text, and says what is open after it.
- **The value is the one that was given**: the text then ends with the digits of the integer (`ends_int`), `true` or `false` (`says`), the number as it was given (`ends`), or the string with each of its bytes as `std::json::quote_byte` has it (`ends_string`).

What no contract says: where the white space stands, that a name is the one that was given, and what `lossy` and `lossy_key` write for bytes that are not UTF-8. The tests do. `string` and `key` ask for a proof that the text is UTF-8, which the language does not yet give for a `&str`; `lossy` asks for nothing.

The unit `json_writer_text` holds the lemmas: a JSON text that is not yet whole, and what stays true when it grows.

**Proof cost** (the compiler of 2027-01-01, Z3 4.15.4): 78 definitions, 733 obligations, total rlimit 14,333,441, the largest single query 501,844. Most of it is the lemmas about a text that grows; no function of the writer needs more than one of them for each thing it adds.

**What the proof refuses.** Of the 95 programs that one wrong edit makes of the writer, the proof refuses 87, nine of which write the same text in every test and are refused for what they could do elsewhere. The 8 it takes are about white space alone, and the tests refuse them.

## Differences from the origin

- `/` is written as it is; the origin writes `\/`. The digits of a `\u` are small; the origin's are capitals. Both are the same string to a reader.
- The origin writes whatever the order of the calls is when its keys and raw values are used by hand, and then the text is none. Here that is refused.

There is no other difference: for 50,000 texts drawn at random (up to five levels, either form), the bytes are the same but for those two.

## What was left out

`f64` and `f32` (the language has no way from a float to its text yet; `number` takes the text), integers wider than `i64`, strings written in parts (`JSONStringWriter`), an indent of one's own, sending the buffer on while it is filled, and the values for `Vec`, `HashMap` and `Option`.

## Tests

`gotgan test` builds `tests/driver.bmb` with the package and runs 150 cases: 50 written by hand, among them calls in a wrong order, and 100 drawn at random, whose expected output was computed by the origin (`tests/reference`, a Cargo project that is not part of the package).
