# Origin of the `cookie` package

## Source

- Crate: `cookie` 0.18.4 (crates.io), "HTTP cookie parsing and cookie jar management. Supports signed and private (encrypted, authenticated) jars."
- Repository: <https://github.com/SergioBenitez/cookie-rs>, commit `583059dead6d14ccbc31ce4941047a7bb8c7601e` (from the crate's `.cargo_vcs_info.json`).
- Files read: `src/lib.rs`, `src/parse.rs`.
- Licence of the origin: `MIT OR Apache-2.0`. The texts are kept unchanged in [`LICENSE-MIT-origin`](LICENSE-MIT-origin) and [`LICENSE-APACHE-origin`](LICENSE-APACHE-origin). The port itself is under the repository's MIT licence.

## What was ported

| Origin (Rust) | Port (BMB, `src/cookie.bmb`) |
| --- | --- |
| `Cookie::parse` | `read` |
| `Cookie::split_parse` | `next`, which gives a `Piece` with its `Pair` |
| `Cookie`'s `Display` (`to_string`) | `write` |
| `Cookie`, its fields | `Cookie` |
| `ParseError` | `Fault` |
| `Cookie::expires` | `expires_at`, with the package `httpdate` |

## Contracts

- `read` gives a cookie exactly when the line says one (`says`), and else the reason (`fails`). The name and the value are what stands before the first `;`, on the two sides of its first `=`, without the blanks around them. An attribute counts when its name is known, whatever the case of its letters, and its value is one that it takes; of two that count for the same thing the last is taken (`seat`).
- `write` gives a line exactly when the cookie can be written (`writable`), and in that line every attribute stands as the cookie has it (`writes`). A cookie can be written when its name is not empty and has no `=`, its texts have no `;`, no control character and no space at an end, its domain is not empty, and its Max-Age is at most 9223372036854775807.
- The line of a cookie is read back as that cookie (`reads`, `trip`), with `Secure` added when the cookie has `Partitioned` or `SameSite=None`, which browsers take only together with it.
- What `write` does not promise: in which order the attributes stand, whether their names and the value of `SameSite` are written with these capitals, and that nothing stands in the line that `read` passes over. The code writes them in the order of the origin, and the tests hold it to that.
- `expires_at` gives the moment that the text of Expires says when it is a date of HTTP, and else nothing.

The proof of the round trip goes attribute by attribute: what a line says stays when `; ` and one more attribute are written after it (`kept`), so each of the eight steps adds one thing and leaves the others.

Every function has a contract with an `ensures`.

**Proof cost** (the compiler of 2026-12-31, Z3 4.15.4): 114 functions and lemmas, 1,347 obligations, total rlimit 18,345,056, the largest single query 502,352.

**Wrong versions.** 329 versions with one change each were tried. The proof refuses 328, among them every one whose output on 20,000 lines differs. The one that is proved behaves the same: `next` with `j <= t.len()` goes round once more at the end of the text and gives the same answer.

## What was changed, and why

- **Expires is a text**, and `expires_at` reads it as a date of HTTP (RFC 9110, section 5.6.7), the form that a server has to write (RFC 6265, section 4.1.1). The origin reads some other forms too, such as `Wed, 21-Oct-2015 07:28:00 GMT`, and passes over a text that is none, so that an earlier Expires of the same line counts.
- **No line with a control character.** The origin writes every text as it is, also one with `;` or a line break, and such a line is read as another cookie or as another header. `write` gives nothing then.
- Only the blanks of ASCII are cut from a text. The origin cuts those of Unicode as well.
- `Secure` is there or not. The origin tells a cookie on which nothing was said of `Secure` from one with `secure(false)`, and writes `SameSite=None` without `Secure` for the second.
- A dot at the beginning of a domain stays in `domain`. The origin's `domain()` leaves it out, and so does its line.
- Of a piece of the Cookie line with two faults, the missing `=` is named first. The origin looks at the characters first.
- The text is bytes: it need not be UTF-8.

There is no other difference: 400,000 lines drawn at random, 286,251 of them with a cookie, are read alike, and the lines written for those cookies are the same, but for the dot, the date and the lines with a control character as said above. The 1,588,723 pieces of the same texts, read as Cookie lines, are the same as well. The first version of the reading to be proved had no difference either.

## What was left out

The jar (`CookieJar`) with its signed and private children, the percent-encoded forms (`parse_encoded`, `encoded`, for which there is the package `percent_encoding`), and `CookieBuilder`.

## Speed

A whole program that reads or writes each line 200,000 times; nanoseconds for each, best of 9 runs.

| Line | Work | Origin | Port |
| --- | --- | ---: | ---: |
| `sid=..; Path=/; Secure; ..` and three like it | read | 216 | 230 |
| | write | 166 | 146 |
| one with `Expires` | read | 359 | 218 |
| | write | 405 | 160 |

The origin reads the date with the rest; the port keeps its text.

## Tests

`gotgan test` builds `tests/driver.bmb` with the package and runs 100 cases of 50 lines each, drawn at random: what is read, the moment of Expires, the line that is written, and the pieces of the text read as a Cookie line. The expected output was computed by the origin crate and by `httpdate` 1.0.4 (`tests/reference/`, a Cargo program depending on `cookie = "=0.18.4"` and `httpdate = "=1.0.4"`).
