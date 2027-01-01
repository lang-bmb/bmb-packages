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
| `Regex::captures`, `captures_iter`, `Captures` | `captures`; `groups` for a match that `next` gave; `group_named` for a name |
| `Regex::replace_all`, `replacen`, a text as `Replacer` | `replace_all`, `replacen` |
| `escape` | `escape` |

`regex_lite_parse` reads the text of a pattern into the tree `regex_lite_re::Re`, `regex_lite_build` lays the tree out as instructions, `regex_lite_vm` runs them over a text, all attempts side by side, `regex_lite_char` has the characters of UTF-8, `regex_lite_mark` goes through a match once more to see where its groups began and ended, `regex_lite_need` finds letters that every match has, and `regex_lite_swap` writes what stands for a match.

## Contracts

- **What a pattern means** is `regex_lite_re::m`: the pattern matches `s[i..j]`. It is the textbook's definition, one line for each kind of pattern, with no word of instructions, threads or an order of search. One or more times (`rounds`) is rounds that each take something, or a single one that takes nothing.
- **A match is one** (`found`): what `find_at` gives is a part of the text that the pattern matches.
- **No match is missed** (`found`, `free`): no match begins before the one given, and when none is given there is none. A match can begin where a character begins.
- **The walk** (`follows`): each `next` gives the first match from where the last one ended; after a match, an empty one at that very place is passed over and the first from the next character on is given.
- **The groups** (`caught`, `part_at`): what is given for a group lies in the match, and the group's own pattern matches it, by the same meaning `m`. Entry 0 is the match.
- **Letters that every match has** (`regex_lite_need::has`): `needle` gives a text that every match of the pattern has in it, so a text without it need not be searched. (`size`, by which the longest is chosen, is without a contract: any choice is right.)
- **A pattern tied to the start of the text** (`pinned`) is looked for there only, which is proved to miss nothing (`nowhere`).

How it is proved. The instructions have a meaning of their own, `acc`: within so many steps, this instruction at this place goes on to a match. The search is proved to answer that (`first`), the layout to have the pattern's meaning in both directions (`sound` and `whole`), and a match of `n` characters to take at most twice the number of instructions times `n` steps (`cost`, `load`), so that the count of steps never decides.

**Not proved, and left to the tests:**

- Which of the matches that begin at one place is given. It is the one that a search that goes back would find first, as in the origin. The contract says that it is one.
- Which round of a repetition a group is given of, and that a group without a place took no part: they are the origin's answers, the last round, by the tests.
- What is written for a match, the names of groups, and how the text put in is read: `replacen`, `replace_all`, `group_named`, `named`, `seen`, `same`, and in `regex_lite_swap` `expand`, `group`, `named`, `number`, `word` are without a contract on what they give. What they put in for a group is what `groups` gives.
- That the tree is what the text of the pattern says. The functions that read it promise only that they stay inside the text and go on, or, where they have no contract at all, nothing: `message`, `escape`, `marked`, `meta`, `again`, `copy`, `all_but`, `tidy`, `fold`, `join`, `joined`, `pair`, `maybe`, `plus`, `star`, `repeat`, `empty`, `letter`, `dot`, `edge`, `perl`, `posix`, `plain`, `single`, `name_is`, `same_text`, `peek`, `peek_blanks`, `in_name`, `in_edge_name`, `is_char`, `is_space`, `wider` are without a contract for that reason. Nothing is taken from them on trust: `new` looks at the finished tree once more, whether its ranges are there and how many instructions it takes (`in_table`, `weigh`), and a wrong tree could only make a pattern mean something else.

**Proof cost** (the compiler of 2027-01-01, Z3 4.15.4): 299 definitions, 4,712 obligations, total rlimit 92,799,296, the largest single query 2,464,962.

**What the proof refuses.** Programs made by one wrong edit each (a comparison or a condition changed, a number, an index or an operator changed), drawn at random.

| Units | drawn | refused by the proof | proved, refused by the tests | proved, the tests pass |
| --- | --- | --- | --- | --- |
| all but the reader of patterns | 90 of 390 | 87 | 1 | 2 |
| `regex_lite_parse` | 60 of 1,114 | 15 | 41 | 4 |
| `regex_lite_mark`, `regex_lite_need`, `regex_lite_swap` | 60 of 345 | 46 | 13 | 1 |

The one is in `escape`, and the two begin a count at 1 that only bounds the work. The second line is what "left to the tests" means: three of four mistakes in reading a pattern are the tests' to find. When they were first counted the tests let 12 of the 60 pass; the cases for every character at every place were added for that. In the third line the tests let 4 pass until a table of every ASCII character after `$1`, and patterns with sixteen groups, were added; the one left changes an argument that only the proof reads. The first two lines are those of version 0.1.0. The 4 of the second that still pass change no answer: two are estimates of a size that is looked at again later, two a comparison at a value that cannot matter.

## Differences from the origin

- `(?i)` adds the other case of every letter of a range. The origin adds only one part of a range that has letters of both cases and does not hold all of them: `(?i)[Z-a]` does not match `z` there, and `(?i)[Y-b]` not `y`.
- The name of a group is made of ASCII letters, digits, `_`, `.`, `[` and `]`. The origin takes the letters of every script.
- A pattern takes at most 262,144 instructions, and `{n,m}` at most 5,000 times that may be left out. The origin counts bytes (10 MB) and can be told another limit.
- Repetitions with a count are written out in the tree, so that the meaning needs no word for them.

- A text may be any bytes; the origin takes only UTF-8. A byte that begins no character (one of a longer form of a character, of half of a pair, of a number past U+10FFFF, of one cut short) is a character of its own, U+FFFD, so `.` matches it and no letter does. Version 0.1.0 read a longer form as the character: it found `A` in the bytes C1 81. The proof that a needed letter is in the text did not hold for that, and so it was found.
- What a group matched is kept for every place of the match, so `captures` and `groups` take memory in proportion to the length of the match, where the origin keeps the places of each attempt.

There is no other difference: of 1,440,000 pairs of a pattern and a text drawn at random the matches are the same, and of 660,000 with a text to put in the groups and the replaced texts.

## What was left out

`split` and the forms of `replace` that take a function, which `next` and `groups` are enough for; `RegexBuilder`, whose options can be written in the pattern as `(?i)`, `(?m)`, `(?s)`, `(?R)`, `(?U)`, `(?x)`.

## Speed

Every match in a text of 393 kB in which words, dates and addresses are drawn at random, by a whole program, least of five runs, in milliseconds.

| Pattern | matches | origin | this package | ratio |
| --- | --- | --- | --- | --- |
| `error` | 5,448 | 13.8 | 14.0 | 1.01 |
| `\d{4}-\d{2}-\d{2}` | 5,352 | 16.1 | 18.3 | 1.14 |
| `\w+` | 92,297 | 28.7 | 34.7 | 1.21 |
| `(?i)USER\|get` | 10,932 | 21.1 | 20.3 | 0.96 |
| `[가-힣]+` | 5,620 | 13.1 | 13.6 | 1.04 |
| `(?m)^.*html.*$` | 3,007 | 23.5 | 32.6 | 1.39 |
| `(\d+\.){3}\d+` | 5,465 | 16.0 | 19.5 | 1.22 |
| `\b\w{4}\b` | 21,794 | 17.4 | 20.9 | 1.20 |
| `zzz` | 0 | 10.4 | 16.9 | 1.62 |
| `(a\|b\|c\|d\|e)*f` | 0 | 27.8 | 69.3 | 2.49 |
| `^$` | 0 | 2.3 | 2.6 | 1.13 |

Patterns with groups take up to 1.3 times what they took in version 0.1.0: the instructions that say where a group begins and ends are gone through in a plain search too.

Every match with its groups, and the text with each replaced by `<$1>`, in a text of 390 kB:

| Pattern | origin | this package | ratio |
| --- | --- | --- | --- |
| `(\w+)` | 59.6 | 140.8 | 2.36 |
| `(\d{4})-(\d{2})-(\d{2})` | 33.1 | 41.9 | 1.27 |
| `(?m)^(.*)html(.*)$` | 50.8 | 107.4 | 2.11 |
| `(?:(\d+)\.){3}(\d+)` | 35.3 | 47.2 | 1.34 |
| `(?<k>\w)=(?<v>\d+)` | 36.4 | 45.0 | 1.24 |
| `(?s)(.*)` | 31.5 | 66.5 | 2.11 |
| `((\w)\|(\s))+` | 83.3 | 266.5 | 3.20 |

The time is proportional to the text: `(a*)*b`, `(a|aa)+$`, `(x+x+)+y` and `(?:a?){30}a{30}` on 20,000 and 40,000 of the same letter take tens of milliseconds at most.

## Tests

`gotgan test` builds `tests/driver.bmb` with the package and runs 3,929 cases: the 445 of the origin's `testdata` that its own runner uses for this crate (`tests/cases.txt`, written by `tests/reference/cases.py`), 19 on texts that are not UTF-8 (`tests/bytes.txt`), and 3,465 whose expected output was computed by the origin (`tests/reference`, a Cargo project that is not part of the package): one pattern for each error, every ASCII character at each of 14 places where a pattern gives characters a meaning, the blanks of `(?x)`, every class over all of ASCII, 600 patterns and texts drawn at random, and for groups and replacing 400 drawn at random and every ASCII character next to `$1` and a name.
