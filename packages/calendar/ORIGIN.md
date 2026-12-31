# Origin of the `calendar` package

## Source

- Crate: `time` 0.3.55 (crates.io), "Date and time library", with the part of `time-core` 0.1.9 it takes its calendar functions from.
- Repository: <https://github.com/time-rs/time>, commit `857d9c404c5b6f6cb64d1bfa604c695be3369e12` (from the crate's `.cargo_vcs_info.json`).
- Files read: `src/date.rs`, `src/month.rs`, `src/weekday.rs`, `src/util.rs`, `src/error/component_range.rs`, `src/internal_macros.rs`, `time-core`'s `src/util.rs`, and the tests `tests/integration/date.rs`, `month.rs`, `weekday.rs`, `util.rs`.
- Licence of the origin: `MIT OR Apache-2.0` (its `Cargo.toml`), "Copyright (c) Jacob Pratt et al.". This port uses it under the MIT licence. The origin's licence texts are kept unchanged in [`LICENSE-MIT-origin`](LICENSE-MIT-origin) and [`LICENSE-APACHE-origin`](LICENSE-APACHE-origin). The port itself is under the repository's MIT licence.

## What was ported

The date arithmetic: no time of day, no time zone, no text. The names are the origin's.

| Origin (Rust) | Port (BMB, `src/calendar.bmb`) |
| --- | --- |
| `Date` (the years -9999 to 9999, the origin's default) | `Date { year, ordinal }` with the invariant that it is a date |
| `from_calendar_date`, `from_ordinal_date`, `from_iso_week_date`, `from_julian_day` | the same |
| `year`, `month`, `day`, `ordinal`, `iso_week`, `sunday_based_week`, `monday_based_week`, `weekday`, `to_calendar_date`, `to_iso_week_date`, `to_julian_day` | the same; the two that give a tuple give a struct (`CalendarDate`, `IsoWeekDate`), and `to_ordinal_date` is `year` and `ordinal` |
| `next_day`, `previous_day` | the same |
| `checked_add`, `checked_sub`, `saturating_add`, `saturating_sub` of a `SignedDuration` | `checked_add_days` and so on, of a number of days (the origin uses the whole days of the duration alone) |
| `Date - Date` | `days_since` |
| `Ord for Date` | `cmp` (-1, 0 or 1) |
| `next_occurrence`, `prev_occurrence`, `nth_next_occurrence`, `nth_prev_occurrence` | the same, giving `None` where the origin panics |
| `replace_year`, `replace_month`, `replace_day`, `replace_ordinal` | the same |
| `Month`, `Weekday` and their `next`, `previous`, `nth_next`, `nth_prev`, numbers; `Month::length`; `TryFrom<u8> for Month` | the same; `Month::from_number` |
| `util::is_leap_year`, `days_in_year`, `days_in_month`, `weeks_in_year` | the same |
| none: `from_unix_day`, `to_unix_day` | the date a number of days after 1970-01-01, and back, for texts that say a moment; `humantime` and `httpdate` use them |
| `error::ComponentRange` (`name`, `is_conditional`, `Display`) | `ComponentRange` with the component as an enum, `name`, `message` |

## Contracts

Every function is specified exactly, except the two that write the text of an error, and `bmb verify` proves all of it with no `assume`, no `#[external_body]` and no unproved termination. The specification is a definition of the calendar that does not mention how anything is computed:

- `leap`, `year_len`, `month_len`: the rule of the Gregorian calendar.
- `new_year(y)`: the Julian day number of January 1. It is a formula, so two lemmas say that it is the right one: `year_step` (the next year begins the days of this year later, for every `i32`) and `epoch` (1970-01-01 is the day 2440588).
- `day_number(d)`: the Julian day number of a date. `before_month(m)`: the sum of the lengths of the months before `m`, by recursion. `month_of`, `day_of`: the month and the day in it.
- `weekday_of(n)`, `first_monday(y)`: the days of the week, and the Monday of the week that holds January 4, which is the ISO definition of the first week. `in_week(d, y, w)` puts a date in its ISO week.

What is proved with them:

- **Every conversion is right, in both directions.** `from_julian_day(n)` gives the date whose day number is `n`, and an error only for the numbers of no date of the range; `to_julian_day` gives the day number. The same holds for calendar dates, ordinal dates and ISO week dates. Each error is proved to come exactly when no date exists, with the component the origin names.
- **Conversions undo each other**: a day number, a calendar date and an ISO week date belong to one date alone (`same_day`, `same_calendar_date`, `same_week_date`).
- **The order of the fields is the order of time** (`later`, `cmp`).
- **Moving by days** (`moved`, `moved_back`): the result is that many days away, and `None` exactly when that leaves the range. The occurrence methods are the same statement with the distance to the day of the week.
- **The two simple week numbers** are given by a formula, with a lemma (`week_from_step`) that it starts at 1 or 0 and grows by one exactly when a week begins.

**The origin's fast formulas are kept and proved.** The origin avoids divisions with multiplications by constants:

- `from_julian_day` finds the century and the year with two 64-bit products. Both are proved over the whole range by linear arithmetic, in `century_product` and `year_product`.
- `is_leap_date_year` is one multiplication, one mask and one comparison, proved equal to the rule by a bit-vector query.
- `month_day` finds the month and the day with two products, `days_in_month_leap` uses the bit formula `30 | m ^ (m >> 3)`, and `to_julian_day` the origin's divisions of a year moved up by 999999.

**What is not stated:** the text of an error (`name`, `message`) has no contract. The tests compare it.

## Proof cost

78 definitions, 481 obligations, 11.2 million units of solver resource, about 12 seconds without a cache on one machine. The 74 of version 0.1.0 are proved with each of five solver seeds (`bmb stability`). The dearest are `from_iso_week_date` (3.3 million), `from_julian_day` (1.9) and `to_iso_week_date` (1.9).

An earlier proof of `weeks_in_year` held with three of the five seeds only. Splitting it (`first_weekday`, `weekday_moves`) made it stable and took a third off the cost of the package.

**How strong the contracts are.** `bmb mutate` makes 549 one-place changes of the functions. The proof refuses 528. All 21 it accepts were read, and none changes a result: the bounds of the early exits in `checked_add_days` and `checked_sub_days` (8), the shortcut for a date that stays in its year (4), `days < 0` against `days <= 0` where both ways give the same date (4), the shortcuts `day > 28` and `week > 52` (2), the absolute value of the year 0 (2), and a constant of `month_day` that is right with 3917 and 3918 (1). Of the 528, 86 are refused because the solver does not decide them: 85 of these do change a result and one does not (31745 for 31744 in the leap year formula).

## What was changed, and why

- **`Date` is two fields**, not one packed `i32` with the leap year in a bit. The origin reads the leap bit where the port computes it again.
- **`is_leap_year` for any `i32` is written with `%`.** The origin has a second formula, on 64 bits, for all years. Its equality with the rule is not decided within the resource limit, so the port does not use it. Dates use the 32-bit formula, which is proved.
- **`weeks_in_year` computes the day of the week of January 1** instead of matching `year % 400` against 71 numbers (BMB has no `match` on an integer). It needs `year < i32::MAX`, since its contract speaks of the year after.
- **`from_iso_week_date` and `weekday` use one remainder** where the origin matches the 13 values of a signed one.
- **`replace_month`, `replace_day` and `replace_ordinal` call the constructors** in place of repeating them; the errors are the same.
- **A panic is `None`**, in the four occurrence methods. The origin has these as private `checked_` versions.

## What was left out

- Years beyond 9999 (the feature `large-dates`).
- `SignedDuration`, `Time`, `PlainDateTime` and everything that needs them: `midnight`, `with_time`, `with_hms` and its variants.
- Text: `format`, `parse`, `Display`, `Debug`, `FromStr`.
- The iterators (`iter_to`, `iter_from`), `Hash`, serde, quickcheck and rand support.

## Tests

The test suite is declared in `package.json` and run by `gotgan test` on `tests/driver.bmb`.

- `tests/cases.txt`: 1,492 cases, the rows of the origin's table tests. `rust2bmb --extract` read 1,961 rows off the four test files; 1,905 are here (many state the same thing twice, and `ord` and `to_ordinal_date` give more than one case a row) with the tests that are no tables. The other 56 are left out: 41 on text, 12 on a time of day, 2 on years beyond 9999, and `partial_ord`, which repeats `ord`.
- `tests/reference.txt`: 440 cases computed by the origin crate (`tests/reference`), each one number for many results. `days` covers **every one of the 7,304,484 dates of the range** and all that is read off each, `inputs` every year with every month and the days 0 to 33, the days of the year 0 to 368 and the weeks 0 to 55 (dates and errors), `moves` two million pseudo-random dates moved and changed.

There is no difference from the origin. The first complete version of the port had none either: the proof was finished before the first test ran.
