# Origin of the `mime` package

## Source

- Crate: `mime` 0.3.17 (crates.io), "Strongly Typed Mimes".
- Repository: <https://github.com/hyperium/mime>, commit `ce5062d216bf757a0ed3fc70f0fe255d1c8d74ae` (from the crate's `.cargo_vcs_info.json`).
- Files read: `src/lib.rs`, `src/parse.rs`.
- Licence of the origin: `MIT OR Apache-2.0`. The texts are kept unchanged in [`LICENSE-MIT-origin`](LICENSE-MIT-origin) and [`LICENSE-APACHE-origin`](LICENSE-APACHE-origin). The port itself is under the repository's MIT licence.

## What was ported

| Origin (Rust) | Port (BMB, `src/mime.bmb`) |
| --- | --- |
| `str::parse::<Mime>` | `parse` |
| `MimeIter` | `next`, which gives an `Item` |
| `Mime`, its text (`as_ref`) and the places in it | `Mime`, `text`, `fields` |
| `Mime::type_`, `subtype`, `suffix`, `get_param` | `kind`, `subtype`, `suffix`, `param`, each a `Span` of the text |
| `Mime::params` | `fields` |
| `essence_str`, compared with a text | `is` |
| `==` | `eq` |
| `FromStrError` | `Fault` |

New here: `new` builds a media type from a type and a subtype, and `add` puts a parameter behind the others, in quotes when it needs them.

## Contracts

- `parse` gives a media type exactly when nothing is wrong with the text (`wrong`), and else the first thing that is. What it gives is what the text says (`says`): where the parts and every parameter stand, and the text with small letters in the type, the subtype, the names and the value of `charset`, and every other value as it was.
- Every media type that a function here gives is `sound`: its own text is a media type, and says that same one. So what `new` and `add` build is read back as it is, whatever was added.
- `new` and `add` say exactly when they refuse: a name that is no token; a value that is empty or has a quote, a backslash or a control character; no room (`roomy`). `add` keeps the type and all parameters before, and the last one is the name and the value that were given (`gains`).
- `next` gives the entry of a list that begins at the first byte from `i` on where a type can begin (`entry`), read as `parse` reads it.
- `param` gives the first parameter of the name, whatever the case (`value_of`); `eq` says whether type, subtype and the parameters in their order are the same (`alike`).

Every function has a contract with an `ensures`.

**Proof cost** (the compiler of 2026-12-31, Z3 4.15.4): 117 functions and lemmas, 1,416 obligations, total rlimit 23,616,552, the largest single query 501,974.

**Wrong versions.** 662 versions with one change each were tried. The proof refuses 661, among them each of the 510 that answer the cases wrongly or stop. The one that is proved behaves the same: `next` with `j <= t.len()` goes round once more at the end of the text and finds nothing there.

The proof found one thing on the way. `add` was first allowed on every media type whose last value is not empty. That is wrong for `a/`, which the origin reads and so does the port: `a/; b=c` is not read.

## What was changed, and why

- **`==` looks at the values.** The origin's `==` compares only the names of the first parameters: `text/plain; charset=utf-8` is equal to `text/plain; charset=latin1` there, and `text/plain; a=b; c=d` to `text/plain; a=b`.
- **The charset of `a/b; charset="utf-8"; c=d` is `utf-8`.** The origin gives `"utf-`: it forgets the quote when a parameter follows.
- **A list may hold any bytes.** The origin's iterator stops the program (a panic) when the text has a character outside ASCII where a type should begin.
- The text is bytes: it need not be UTF-8. An error does not repeat the byte that is wrong.
- `is` compares without regard to the case of what is given.

As in the origin, a backslash in quotes is a byte like any other, so `"a\"b"` ends at its second quote and is refused (RFC 9110, section 5.6.4, would read it as `a"b`); a blank before a `;` is taken only after a quoted value; `""` is refused, and an empty value is read at the end of the text only.

There is no other difference: 300,000 lines drawn at random, 48,892 of them media types, are answered alike, and their 1,281,092 entries as lists too. The first version of the reading to be proved had no difference either.

## What was left out

The constants (`TEXT_HTML` and the rest), the order and the hash of `Mime` (those of its text), and the macros of the origin's older versions.

## Speed

Nanoseconds for each, best of 7 runs of a whole program.

| Work | Origin | Port |
| --- | ---: | ---: |
| read a media type (the mean of four, 16 to 67 bytes) | 88 | 79 |
| read an `Accept` line of 6 entries | 397 | 414 |
| ask for `charset` and for `text/html` | 10.6 | 2.4 |

The port gives the answer to a question from the places that reading found, and the origin compares without regard to case.
