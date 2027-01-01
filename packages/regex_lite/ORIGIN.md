# Origin of the `regex_lite` package

## Source

- Crate: `regex-lite` 0.1.9 (crates.io), "A lightweight regex engine that optimizes for binary size and compilation time."
- Repository: <https://github.com/rust-lang/regex>, commit `0c07fae444adf0802d84455e689f1143d2dd7790`, `regex-lite` (from the crate's `.cargo_vcs_info.json`).
- Files read: `src/hir/mod.rs`, `src/hir/parse.rs`, `src/nfa.rs`, `src/pikevm.rs`, `src/utf8.rs`, `tests/string.rs`.
- Licence of the origin: `MIT OR Apache-2.0`. The two texts are kept unchanged in [`LICENSE-MIT-origin`](LICENSE-MIT-origin) and [`LICENSE-APACHE-origin`](LICENSE-APACHE-origin). `tests/cases.txt` holds the repository's `testdata`, which the crate `regex` 1.13.2 carries under the same licence. The port itself is under the repository's MIT licence.

## What was ported

| Origin (Rust) | Port (BMB) |
| --- | --- |
| `Regex::new`, `Error` | `regex_lite::new`, `regex_lite_parse::Why`, and `message` for the origin's words |
| `Regex::find`, `find_at`, `is_match` | `find`, `find_at`, `is_match` |
| `Regex::find_iter` | `walk` and `next` |
| `escape` | `escape` |

`regex_lite_parse` reads the text of a pattern into the tree `regex_lite_re::Re`, `regex_lite_build` lays the tree out as instructions, `regex_lite_vm` runs them over a text, all attempts side by side, and `regex_lite_char` has the characters of UTF-8.

## Contracts

- **What a pattern means** is `regex_lite_re::m`: the pattern matches `s[i..j]`. It is the textbook's definition, one line for each kind of pattern, with no word of instructions, threads or an order of search. One or more times (`rounds`) is rounds that each take something, or a single one that takes nothing.
- **A match is one** (`found`): what `find_at` gives is a part of the text that the pattern matches.
- **No match is missed** (`found`, `free`): no match begins before the one given, and when none is given there is none. A match can begin where a character begins.
- **The walk** (`follows`): each `next` gives the first match from where the last one ended; after a match, an empty one at that very place is passed over and the first from the next character on is given.
- **A pattern tied to the start of the text** (`pinned`) is looked for there only, which is proved to miss nothing (`nowhere`).

How it is proved. The instructions have a meaning of their own, `acc`: within so many steps, this instruction at this place goes on to a match. The search is proved to answer that (`first`), the layout to have the pattern's meaning in both directions (`sound` and `whole`), and a match of `n` characters to take at most twice the number of instructions times `n` steps (`cost`, `load`), so that the count of steps never decides.

**Not proved, and left to the tests:**

- Which of the matches that begin at one place is given. It is the one that a search that goes back would find first, as in the origin. The contract says that it is one.
- That the tree is what the text of the pattern says. The functions that read it promise only that they stay inside the text and go on, or, where they have no contract at all, nothing: `message`, `escape`, `meta`, `again`, `copy`, `all_but`, `tidy`, `fold`, `join`, `joined`, `pair`, `maybe`, `plus`, `star`, `repeat`, `empty`, `letter`, `dot`, `edge`, `perl`, `posix`, `plain`, `single`, `name_is`, `same_text`, `peek`, `peek_blanks`, `in_name`, `in_edge_name`, `is_char`, `is_space`, `wider` are without a contract for that reason. Nothing is taken from them on trust: `new` looks at the finished tree once more, whether its ranges are there and how many instructions it takes (`in_table`, `weigh`), and a wrong tree could only make a pattern mean something else.

**Proof cost** (the compiler of 2027-01-01, Z3 4.15.4): 206 definitions, 3,247 obligations, total rlimit 62,730,178, the largest single query 2,464,962.

**What the proof refuses.** Programs made by one wrong edit each (a comparison or a condition changed, a number, an index or an operator changed), drawn at random.

| Units | drawn | refused by the proof | proved, refused by the tests | proved, the tests pass |
| --- | --- | --- | --- | --- |
| all but the reader of patterns | 90 of 390 | 87 | 1 | 2 |
| `regex_lite_parse` | 60 of 1,114 | 15 | 41 | 4 |

The one is in `escape`, and the two begin a count at 1 that only bounds the work. The second line is what "left to the tests" means: three of four mistakes in reading a pattern are the tests' to find. When they were first counted the tests let 12 of the 60 pass; the cases for every character at every place were added for that. The 4 that still pass change no answer: two are estimates of a size that is looked at again later, two a comparison at a value that cannot matter.

## Differences from the origin

- `(?i)` adds the other case of every letter of a range. The origin adds only one part of a range that has letters of both cases and does not hold all of them: `(?i)[Z-a]` does not match `z` there, and `(?i)[Y-b]` not `y`.
- The name of a group is made of ASCII letters, digits, `_`, `.`, `[` and `]`. The origin takes the letters of every script.
- A pattern takes at most 262,144 instructions, and `{n,m}` at most 5,000 times that may be left out. The origin counts bytes (10 MB) and can be told another limit.
- Repetitions with a count are written out in the tree, so that the meaning needs no word for them.

There is no other difference: of 1,440,000 pairs of a pattern and a text drawn at random the answers are the same.

## What was left out

What the groups matched (`captures`), so groups with a name are read and the name is checked, but it cannot be asked for; `replace`, `split`, which `next` is enough for; `RegexBuilder`, whose options can be written in the pattern as `(?i)`, `(?m)`, `(?s)`, `(?R)`, `(?U)`, `(?x)`.

## Speed

Every match in a text of 393 kB in which words, dates and addresses are drawn at random, by a whole program, least of nine runs, in milliseconds.

| Pattern | matches | origin | this package | ratio |
| --- | --- | --- | --- | --- |
| `error` | 5,448 | 10.9 | 12.0 | 1.10 |
| `\d{4}-\d{2}-\d{2}` | 5,352 | 13.0 | 14.0 | 1.07 |
| `\w+` | 92,297 | 23.5 | 26.6 | 1.13 |
| `(?i)USER\|get` | 10,932 | 17.4 | 16.9 | 0.98 |
| `[가-힣]+` | 5,620 | 10.9 | 10.3 | 0.94 |
| `(?m)^.*html.*$` | 3,007 | 22.5 | 23.6 | 1.05 |
| `(\d+\.){3}\d+` | 5,465 | 15.8 | 14.7 | 0.93 |
| `\b\w{4}\b` | 21,794 | 16.3 | 18.4 | 1.13 |
| `zzz` | 0 | 9.9 | 16.6 | 1.68 |
| `(a\|b\|c\|d\|e)*f` | 0 | 27.3 | 54.2 | 1.98 |
| `^$` | 0 | 2.3 | 2.1 | 0.92 |

The time is proportional to the text: `(a*)*b`, `(a|aa)+$`, `(x+x+)+y` and `(?:a?){30}a{30}` on 20,000 and 40,000 of the same letter take tens of milliseconds at most.

## Tests

`gotgan test` builds `tests/driver.bmb` with the package and runs 2,664 cases: the 433 of the origin's `testdata` that its own runner uses for this crate (`tests/cases.txt`, written by `tests/reference/cases.py`), and 2,231 whose expected output was computed by the origin (`tests/reference`, a Cargo project that is not part of the package): one pattern for each error, every ASCII character at each of 14 places where a pattern gives characters a meaning, the blanks of `(?x)`, every class over all of ASCII, and 600 patterns and texts drawn at random.
