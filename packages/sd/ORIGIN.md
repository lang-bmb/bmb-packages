# Origin of the `sd` package

## Source

- Program: `sd` 1.0.0 (Rust), "An intuitive find & replace CLI". It replaces what a pattern matches in files, or from standard input to standard output.
- Repository: <https://github.com/chmln/sd>, commit `eb51bdf11e8bde87e9d983730209c7a147e39fb0`, read as the crate `sd` 1.0.0.
- Files read: `src/main.rs`, `src/cli.rs`, `src/input.rs`, `src/replacer/`, `tests/cli.rs`; `src/lib.rs` of the crate `unescape` 0.1.0, which the origin calls.
- Licence of the origin: MIT, kept unchanged in [`LICENSE-MIT-origin`](LICENSE-MIT-origin). The port itself is under the repository's MIT licence.

## What was ported

| Origin (Rust) | Port (BMB) |
| --- | --- |
| `Replacer::replace`, `replacen` | `sd_swap::swap` |
| `Replacer::new`, `validate_replace`, `unescape`, the command line | `sd_args` |
| `Replacer::replace_file` | `rewrite_file::change`, a package of its own since 0.1.1 |
| `App::run` | `main`: `-p`, `-F` (`-s`), `-n`, `-f`, `-h` |

The pattern is read by the package `regex_lite`. Not ported: colours, `--version`, the pages for the shell's completion.

## Contracts

- **`sd_swap::swap(r, s, t, n)`**, and `swap_at` when the matches are known, gives a text for which `swapped` holds. The replaced matches are the matches of the pattern in the text, one after another from the left with none passed over (`listed`), and they are all there are, or the first `n` when a limit was given (`enough`). What stood before, between and behind them stands in the new text byte for byte and in its order, and nothing else does but what was put in place of the matches (`pieces`). Where the replacement has no `$`, exactly its bytes stand in each place.
- **What is written to the disk** is the work of the package `rewrite_file`, whose functions promise nothing that is proved: the language has no model of the disk. It is tested instead, see below.

The new text is made by code that promises little, and checked against the contract before it is given. If the check failed, the program would say so and change nothing; no text has been found for which that happens.

**Not proved, and left to the tests:** what `$1` and its kind put in place of a match; the reading of the command line, of the flags and of the escapes in the replacement. These functions have a contract without an `ensures` for that reason: `main::file`, `main::input`, `main::run`, `sd_args::bytes`, `sd_args::digit`, `sd_args::has`, `sd_args::is_none`, `sd_args::long`, `sd_args::number`, `sd_args::pattern`, `sd_args::read`, `sd_args::short`, `sd_args::unclear`, `sd_args::unescaped`, `sd_args::with`, `sd_swap::copy` (this one copies, and what it copied is checked).

**Proof cost** (the compiler of 2027-01-01, Z3 4.15.4): 27 definitions, 202 obligations, total rlimit 1,215,698, the largest single query 75,515.

## What was changed, and why

- **How a file is written** (the package `rewrite_file`). The origin writes the new text to a file beside the old one and renames it over the old one, and gives it the old one's mode. The standard library of BMB can neither read nor set a mode, so this package copies the old text to `NAME.sd-old`, reads the copy back, writes the file in place, reads that back too, and takes the copy away. Hard links stay whole; with the origin they come apart. At each step the old bytes stand whole in the file or in the copy, and a message names the copy when one is left. **The copy has the mode of any new file**: while the program works, others may read the copy of a file that they may not read itself. Another program that reads the file at that moment may see half of it.
- **A copy that stands already** is not written over, and the file is refused: it may be what an earlier run that was cut off has left.
- **A match of nothing** does not stand between the bytes of one character. The origin puts the replacement there, and the text is no UTF-8 any more: `sd '' '-'` on `é`.
- **Words** are made of ASCII letters, digits and `_`, and `\d` and `\s` are ASCII too, as in `regex_lite`. This shows in `-f w`, `\b` and `\w` beside letters past ASCII.
- **The preview** has no colours.

**What the proof refuses.** Of 40 programs made by one wrong edit each in `sd_swap` and `sd_args`, drawn at random, the proof refuses 17. Of the 23 left, 3 give the same answers and the stored cases find 20: most of these are in the reading of the flags and the escapes, which is not proved.

## Speed

Seconds, least of three runs, on a text of 200,000 lines (8.9 MB) from standard input:

| Pattern, replacement | origin | this package |
| --- | --- | --- |
| `foo`, `x` | 0.05 | 0.24 |
| `[0-9]+`, `<$0>` | 0.11 | 0.27 |
| `zzz` (no match), `x` | 0.04 | 0.18 |
| `(\w+) (\w+)`, `$2 $1` | 0.20 | 1.04 |

The time includes the check of what is written.

## Tests

`gotgan test` builds `tests/driver.bmb` with the package. `tests/reference.txt` holds what the origin writes for the cases of its own tests and for 600 cases drawn at random (`tests/reference/cases.py`). `tests/cases.txt` holds the cases where this package does otherwise on purpose.

`tests/reference/files.py SD` runs the program on files: the origin's own cases on a plain file, through a symbolic link and on a file with two names, and then 168 runs in which one step fails, all steps from one on fail, or the program is killed at a step (`tools/reference/faults.py`). In each of them the old text stood whole in the file or in the copy, or the new one in the file, and the program ended with 0 only when the file was changed.

Beyond the stored cases, 18,000 random cases were given to both programs, 17,022 of them answered and the others refused by both; no answer differed.
