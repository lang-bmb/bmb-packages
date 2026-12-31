# Origin of the `humantime` package

## Source

- Crate: `humantime` 2.4.0 (crates.io), "A parser and formatter for std::time::{Duration, SystemTime}".
- Repository: <https://github.com/chronotope/humantime>, commit `fc092817fa8689298eaac28ff49bd8bede4ff605` (from the crate's `.cargo_vcs_info.json`).
- Files read: `src/date.rs`, `src/duration.rs`.
- Licence of the origin: `MIT OR Apache-2.0`. The texts are kept unchanged in [`LICENSE-MIT-origin`](LICENSE-MIT-origin) and [`LICENSE-APACHE-origin`](LICENSE-APACHE-origin). The port itself is under the repository's MIT licence.

## What was ported

| Origin (Rust) | Port (BMB, `src/humantime.bmb`) |
| --- | --- |
| `parse_rfc3339`, `parse_rfc3339_weak` | `read`, with `loose` for the second |
| `format_rfc3339`, and with `_seconds`, `_millis`, `_micros`, `_nanos` | `write`, with a `Precision` |
| `parse_duration` | `read_span` |
| `format_duration` | `write_span` |
| `std::time::SystemTime`, `Duration` | `Moment`, `Span`: seconds and nanoseconds |

The days are those of the package `calendar`: the origin has its own arithmetic for them.

## Contracts

- `read` gives a moment exactly when the text is one (`moment`): a date that there is, from 1970 on, a time of the day, digits after a point, and `Z` or `+00:00`. The moment is the one that the text says (`says`): its days are counted by `calendar`'s day number.
- When it gives none it says why, and which reason comes first (`refused`): a sign between the numbers that is missing or a text that is too short, then one of the first 14 digits that is none, then a number out of its range, then what stands after the seconds.
- `write` gives a text that says the moment, ending in `Z`, with the digits that the precision keeps, and nothing exactly when the year is past 9999. The text is one that `read` takes, so reading it gives the moment back.
- `read_span` gives a length of time exactly when the text is one (`span`), and it is the one that the text says (`tells`). What a text says is a machine over its bytes (`step`).
- `write_span` gives a text that says the length of time, so reading it gives the length back. Which units it uses is not promised, only tested.

Every function has a contract with an `ensures`.

**Proof cost** (the compiler of 2026-12-31, Z3 4.15.4): 47 definitions, 639 obligations, total rlimit 20,887,261, the largest single query 1,822,870.

**Wrong versions.** Of the 818 one-place changes `bmb mutate` made of version 0.2.0, before its arithmetic of days since 1970 moved to `calendar`, 732 give another answer or end the program on the tests below, and the proof refuses 723. The 9 that it takes write `1years` or `2month`: which name of a unit is written is not promised, only tested. Of the other 86, which give the same answers, 77 are refused.

## What was changed, and why

- **A text that says another time zone is refused.** The origin's `parse_rfc3339_weak` takes digits up to a `+` or a `Z` and does not look at what follows, when there are digits after the seconds: it reads `2018-02-14T00:28:07.5+01:00` as if it were in UTC, an hour off. Its `parse_rfc3339` looks at the last byte only and takes `2018-02-14T00:28:07ZabcZ`.
- **A length of time that does not fit is refused.** The origin ends the program (`overflow in Duration::new`) on `18446744073709551615s 1000000000ns`.
- **Nanoseconds that do not fit in 64 bits together, but do as a length of time,** are added: `9ns 18446744073709551615ns`. The origin refuses the text.
- **Spaces are those of ASCII.** The origin passes over those of Unicode too, between numbers and units.
- The errors do not say where in the text they are, and `read_span` does not say why it refuses.

`tests/cases.txt` has these cases.

## What was left out

The wrapper types (`Duration`, `Timestamp`) that read and write themselves, the messages of the errors, and the micro sign in the output (the origin's feature `mu`).

## Speed

A whole program over 300,000 lines, less what it takes to find the lines; nanoseconds for each, best of 25 runs, measured twice.

| | origin reads | this package reads | origin writes | this package writes |
| --- | --- | --- | --- | --- |
| moments (`2018-02-14T00:28:07.133Z`) | 34 to 46 | 18 to 47 | 44 to 54 | 85 to 110 |
| lengths of time (`2h 37min`) | 57 to 63 | 121 to 122 | 89 to 110 | 223 to 226 |

## Tests

`gotgan test` builds `tests/driver.bmb` with the package and runs 183 cases of up to 20 lines each. `tests/reference.txt` has 179 with 3,568 lines: moments, read strictly and loosely and written with every precision, and lengths of time, each from a list and at random, some of them with a byte changed. The expected output was computed by the origin crate (`tests/reference/`, a Cargo program depending on `humantime = "=2.4.0"`). `tests/cases.txt` has the cases where the origin does otherwise.
