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

A path is given as its bytes, from the directory that the file is in, without a `/` at either end, and with it whether it is a directory. `ignore_line` takes a line apart, `ignore_set` reads its sets, and `ignore_glob` makes its pattern one of the package `glob`.

## Contracts

- **The last line decides** (`decides`): the line that `last` gives speaks of the path, and no later one does; when it gives none, no line does. What "speaks of" means (`hits`) is `ignore_glob::means`: what `gitignore(5)` says of the pattern as it stands in the line.
- **Left out or not** (`out`): a path is left out when that last line does not begin with `!`.
- **Nothing below a directory left out is kept** (`leaves_out`, `above`): the answer is that the path itself is left out or that some directory above it is, whatever a later line says of the path.

- **What a pattern means** (`ignore_glob::fits`): a `*` is any characters but a `/`; a `**` that is a whole name is any directories, and at the end of the pattern anything inside; a `?` is one character but a `/`; a `\` takes the next character as it is; a set is what git reads (`ignore_set::says`: characters, ranges, a `\` in them, classes such as `[:alpha:]`, and where a `]`, a `-` or a `[` stands for itself). A pattern without a `/` before its end is of a name in any directory (`fits_below`).
- **The pattern of `glob` made of it matches the same** (`ignore_glob::same`): for every path. Each token that `glob` reads is linked to the part of the line that it stands for (`linked`).
- **What a line is** (`ignore_line::is_line`): which of its blanks count (`counts`), its `!`, its `/` at the end, whether it speaks of the whole path, and which part is the pattern. When `line` gives none, the line is empty or a comment, or git can match nothing with it: nothing is left for the pattern, or a part of it is broken (`breaks`: a set without its end, a `\` at the end, a class that is not there).

**Not proved, and left to the tests:** that what these definitions say is what git does, which is read from its manual and its answers, and that `read` takes every line of the file, in order.

**Proof cost** (the compiler of 2027-01-02, Z3 4.15.4): 74 definitions, 804 obligations, total rlimit 18,121,032, the largest single query 502,380

**What the proof refuses.** Of 538 programs made by one wrong edit each (a comparison or a condition changed, a number, an index or an operator changed), 60 were drawn at random: the proof refuses all 60. Before what a line means was stated, of 454 such programs 60 were drawn and the proof refused 25; the tests refused 33 of the others, and 2 gave the same answers.

## Differences

From git 2.43.0:

- A character is a character: `?` and `[!a]` match `é`. Git matches bytes, of which that has two.
- `a**` is `a*`, as the manual says of stars that are not a whole name. Git lets them match a `/` when only letters stand before them, since it compares those first and then takes the stars for the beginning.

From the origin, where this package does as git does: `{a,b}` is not a choice, a tab at the end of a line belongs to it, and a line of which the origin says that it cannot be read is one that matches nothing.

There is no other difference from git: for 8,000 files drawn at random (and 440 more for version 0.2.0), with a hundred paths each, the answers are the same (`tests/reference/compare.py`).

## What was left out

What looks for the files and walks directories (`Walk`, `WalkBuilder`, `overrides`, `types`), which the package `ripgrep` does in part, and matching without case.

## Tests

`gotgan test` builds `tests/driver.bmb` with the package and runs 466 files: 400 of lines drawn at random, each asked of up to forty paths, and the tables named above; the answers were written by `git check-ignore`.
