# Origin of the `multer` package

## Source

- Crate: `multer` 3.1.0 (crates.io), "An async parser for `multipart/form-data` content-type in Rust."
- Repository: <https://github.com/rwf2/multer>, commit `09cc7300c9bb7b3bbb30776e87ce14d2bd85588f` (from the crate's `.cargo_vcs_info.json`).
- Files read: `src/lib.rs`, `src/multipart.rs`, `src/buffer.rs`, `src/constants.rs`, `src/content_disposition.rs`, `src/helpers.rs`, `src/field.rs`.
- Licence of the origin: MIT. The text is kept unchanged in [`LICENSE-MIT-origin`](LICENSE-MIT-origin). The port itself is under the repository's MIT licence.

## What was ported

| Origin (Rust) | Port (BMB, `src/multer.bmb`) |
| --- | --- |
| `parse_boundary` | `boundary`, which asks a media type that the package `mime` read |
| `Multipart::next_field`: the bytes before the first part | `open` |
| `Multipart::next_field`: what stands behind a boundary, and the header lines | `next`, which gives a `Part` |
| `Field::chunk`, `Field::bytes` | `data`: how far the data reaches, whether or not its end has come |
| `Field::name`, `file_name`, `content_type`, `headers` | `name`, `file_name`, `kind`, `header` and `Part::headers` |
| `Error` | `Read::Part` where more bytes are needed, `Read::Bad` with a `Fault` where none can help |

The origin is a stream that waits for bytes. Here the caller keeps the bytes and the functions say where things stand in them, so nothing is copied, and nothing is said about how the bytes come. A caller that has read up to a place asks again with more bytes.

New here: `add` writes a field or a file as a part, and `finish` ends the form.

## Contracts

- `data` and `open` give the first place where the boundary may stand (`reach`). Bytes before it are data whatever follows, and where the boundary is cut short at the end of the bytes, the data ends before the cut.
- `next` says what stands behind a boundary (`turn`): two hyphens after the last part; or a part, whose header lines are those that `httparse` reads (`is_part`); or that more bytes are needed; or that something else stands there, or which header line is wrong and where.
- `reach_later`, `part_later`, `head_later` and `wrong_later`: an answer stays right when more bytes come. So the pieces in which a form comes make no difference.
- `header` gives the last header of the name; `param` the first parameter of the name that is not in quotes (`param_of`); `name` and `file_name` what it says, where a backslash before a quote is left out (`tells`).
- `add` writes exactly when it can (`can_give`): a boundary of 1 to 70 printed bytes, names without control characters and without a backslash at the end, a media type that can stand in a header line, and data in which the boundary does not stand. What it writes stays where it is when more is written (`stands_later`).
- **What was written is read back** (`read_again`, `given_one`, `closed`): whatever comes after it, every right answer of `next` there is a part, its data starts where the data was written, `data` ends it where it was written, and its name, the name of its file and its media type are those that were given.

Every function has a contract with an `ensures`.

**Proof cost** (the compiler of 2026-12-31, Z3 4.15.4): 153 functions and lemmas, 1,551 obligations, total rlimit 20,462,597, the largest single query 501,592.

**Versions made wrong on purpose**: 466 versions, each with one comparison, constant or connective of the code changed. The proof refuses 459, among them all 340 whose answers changed, that stopped or that never ended. The seven it accepts give the same answers: `lacks` may always say "I do not know" (its contract promises only what `true` means), a quote that opens a value is never its first byte, and four versions of `seek` take one more or one fewer step at the end of a block or of the text.

## What was changed, and why

- **A parameter in quotes is no parameter.** The origin looks for the letters `name` after a semicolon or a blank anywhere in the header, in quotes too: of `form-data; filename="x; name=b"; name="a"` it gives `b"` as the name of the field.
- **`filename*` and `names` are other parameters.** The origin gives up at the first word that starts with the name it looks for: of `name="a"; filename*=UTF-8''x; filename="y"` it gives no name of a file.
- **The header lines end where they end.** The origin takes the bytes up to the first CR LF CR LF and reads the header lines in them. With an empty line that is a bare LF, which `httparse` takes, the bytes between are lost; and a part without header lines, which RFC 2046 allows, takes its data for them.
- The names of parameters may be in letters of any case (RFC 9110, section 5.6.6).
- A name is bytes and need not be UTF-8. The origin gives nothing for one that is not.
- A parameter starts after a semicolon only. The origin takes `form-data name="a"` and `name="a"` without the first word too.

There is no other difference: 300,000 forms drawn at random, whole and cut short, are answered alike, and so was the first version of the reading to be proved but for one thing: a quote inside a value without quotes opened quotes there. 300,000 forms were also taken apart and written anew, and the origin reads each of them back.

As in the origin, the boundary counts wherever `--` and it stand before the first part, not at the start of a line only; and `%22`, which browsers write for a quote in a name, is given as it stands.

## What was left out

The limits for the size of a field and of the whole form, and the list of the names that are allowed (`Constraints`): a caller has the name and the size of what has come before it takes more. Reading a field as text in another character set, and as JSON.

## Speed

A form read whole, with the names, the names of files and the media types of its parts: microseconds a form, best of seven runs of a whole program. The origin runs without waiting, on bytes that are all there.

| Form | origin | this package |
| --- | --- | --- |
| three short fields, 380 bytes | 2.9 | 0.63 |
| a field and a file of 1 MiB, random bytes | 89 | 203 |
| the same without a CR in the file | 88 | 36 |

The origin looks for two bytes of the boundary at once with the vector instructions that it finds when it runs. Here the CR is looked for in blocks of 64 bytes, and random bytes have one in every 256.
