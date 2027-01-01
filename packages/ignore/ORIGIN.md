# Origin of the `ignore` package

## Source

- Crate: `ignore` 0.4.25 (crates.io), "A fast library for efficiently matching ignore files such as `.gitignore` against file paths."
- Repository: <https://github.com/BurntSushi/ripgrep>, commit `57c190d56eedac90c061a238b63dbfed434fee50`, `crates/ignore` (from the crate's `.cargo_vcs_info.json`).
- Files read: `src/gitignore.rs`. What a line means was taken from the manual of git (`gitignore(5)`) and from what git 2.43.0 answers, which decides where the two differ.
- Licence of the origin: `Unlicense OR MIT`. The two texts are kept unchanged in [`UNLICENSE-origin`](UNLICENSE-origin) and [`LICENSE-MIT-origin`](LICENSE-MIT-origin). The port itself is under the repository's MIT licence.

## What was ported

| Origin (Rust) | Port (BMB) |
| --- | --- |
| `GitignoreBuilder::add_line`, `Gitignore::new` | `ignore::read`, of a whole file's text |
| `Gitignore::matched` | `last`, which gives the line that decides, and `is_out` |
| `Gitignore::matched_path_or_any_parents` | `leaves_out` |

A path is given as its bytes, from the directory that the file is in, without a `/` at either end, and with it whether it is a directory. `ignore_line` makes a line a pattern of the package `glob`.

## Contracts

- **The last line decides** (`decides`): the line that `last` gives speaks of the path, and no later one does; when it gives none, no line does. What "speaks of" means (`hits`) is the meaning of patterns that `glob` states, with `/` matched only by `/`.
- **Left out or not** (`out`): a path is left out when that last line does not begin with `!`.
- **Nothing below a directory left out is kept** (`leaves_out`, `above`): the answer is that the path itself is left out or that some directory above it is, whatever a later line says of the path.

**Not proved, and left to the tests:** that the pattern made of a line means what git means by the line. The functions that make it are without a contract on that: `ignore_line::add`, `ignore_line::class`, `ignore_line::has`, `ignore_line::is_some`, `ignore_line::letter`, `ignore_line::name`, `ignore_line::part`, `ignore_line::pattern`, `ignore_line::written`. A line that git can match with nothing (a set without its end, a `\` at the end, a class that is not there) is passed over, which is the same.

**Proof cost** (the compiler of 2027-01-01, Z3 4.15.4): 22 definitions, 168 obligations, total rlimit 2,107,482, the largest single query 500,458

**What the proof refuses.** Of 454 programs made by one wrong edit each (a comparison or a condition changed, a number, an index or an operator changed), 60 were drawn at random: the proof refuses 25, the tests 33, and 2 give the same answers. When they were first counted the tests let 8 pass; a table of every class and of sets with `!`, `-`, `]` in every order, each asked of every ASCII character, was added for that.

## Differences

From git 2.43.0:

- A character is a character: `?` and `[!a]` match `é`. Git matches bytes, of which that has two.
- `a**` is `a*`, as the manual says of stars that are not a whole name. Git lets them match a `/` when only letters stand before them, since it compares those first and then takes the stars for the beginning.

From the origin, where this package does as git does: `{a,b}` is not a choice, a tab at the end of a line belongs to it, and a line of which the origin says that it cannot be read is one that matches nothing.

There is no other difference from git: for 8,000 files drawn at random, with a hundred paths each, the answers are the same (`tests/reference/compare.py`).

## What was left out

What looks for the files and walks directories (`Walk`, `WalkBuilder`, `overrides`, `types`), which the package `ripgrep` does in part, and matching without case.

## Tests

`gotgan test` builds `tests/driver.bmb` with the package and runs 466 files: 400 of lines drawn at random, each asked of up to forty paths, and the tables named above; the answers were written by `git check-ignore`.
