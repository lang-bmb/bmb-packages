# Origin of the `httpdate` package

## Source

- Crate: `httpdate` 1.0.4 (crates.io), "HTTP date parsing and formatting".
- Repository: <https://github.com/pyfisch/httpdate>, commit `6b44e51cc14940487fca0a12b86efab6ff082f88` (from the crate's `.cargo_vcs_info.json`).
- Files read: `src/lib.rs`, `src/date.rs`.
- Licence of the origin: `MIT OR Apache-2.0`. The texts are kept unchanged in [`LICENSE-MIT-origin`](LICENSE-MIT-origin) and [`LICENSE-APACHE-origin`](LICENSE-APACHE-origin). The port itself is under the repository's MIT licence.

## What was ported

| Origin (Rust) | Port (BMB, `src/httpdate.bmb`) |
| --- | --- |
| `parse_http_date` | `read` |
| `fmt_http_date` | `write` |
| `HttpDate` | `Parts`: what a text says |
| `std::time::SystemTime` | seconds since 1970-01-01T00:00:00Z |

The days are those of the package `calendar`: the origin has its own arithmetic for them.

## Contracts

- `read` gives a moment exactly when the text, without the ASCII spaces around it, is a date of HTTP (`date`), and the moment is the one that it says (`says`). A text is a date when it has the shape of one of the three forms of RFC 9110, section 5.6.7 (`Sun, 06 Nov 1994 08:49:37 GMT`, `Sunday, 06-Nov-94 08:49:37 GMT`, `Sun Nov  6 08:49:37 1994`), names a date that there is from 1970 on and a time of the day, and names the day of the week that the date falls on.
- `write` gives the first form, 29 bytes that say the moment, and nothing exactly when the year is past 9999. The text is one that `read` takes, so reading it gives the moment back.

Every function has a contract with an `ensures`.

**Proof cost** (the compiler of 2026-12-31, Z3 4.15.4): 35 functions and lemmas, 441 obligations, total rlimit 6,210,062, the largest single query 500,998.

**Wrong versions.** `bmb mutate` makes 658 one-place changes of the functions here and of the two of `calendar` that they use. 629 give another answer or end the program on the tests below, and the proof refuses every one. Of the other 29, which give the same answers, it refuses 26; the 3 that it takes change the size of a buffer set aside in advance and a date in a branch that is never reached. 122 of the 658 were judged with the solver limited to 128 MB, an eighth of its usual limit.

## What was changed, and why

- **Nothing is `None`.** The origin gives an error without a content, and ends the program when it writes a moment past the year 9999.
- The text is bytes: one that is not UTF-8 is no date.

There is no other difference: 1.2 million texts, right ones, ones with a byte changed and ones with parts drawn at random, are read alike, and a moment of each of the 2,932,898 days from 1970 to 10000 is written alike. The first version of the port to be proved had none either.

The contract was written from the RFC and version 1.0.3, and asks for the space before the time of the day in the second form. Version 1.0.3 took any byte there (`06-Nov-94X08:49:37`); 1.0.4 has that mended.

## What was left out

The order and the hash of `HttpDate`, which are those of the seconds.

## Speed

A whole program over 100,000 texts read nine times, less what it takes to find the lines; nanoseconds for each, best of 25 runs.

| | origin | this package |
| --- | --- | --- |
| read `Sun, 06 Nov 1994 08:49:37 GMT` | 100 | 54 |
| read `Sunday, 06-Nov-94 08:49:37 GMT` | 95 | 55 |
| read `Sun Nov  6 08:49:37 1994` | 105 | 55 |
| write | 84 | 51 |

The origin finds the day of the week by making the date again from the seconds; the port takes a remainder.

## Tests

`gotgan test` builds `tests/driver.bmb` with the package and runs 163 cases of up to 50 lines each, 8,090 lines in all: the texts of the origin's own tests, every day of the week on the days around the ends of the months of four years, every year of two digits, and texts and moments at random. The expected output was computed by the origin crate (`tests/reference/`, a Cargo program depending on `httpdate = "=1.0.4"`).
