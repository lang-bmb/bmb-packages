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

`regex_lite_parse` reads the text of a pattern into the tree `regex_lite_re::Re`, `regex_lite_build` lays the tree out as instructions, `regex_lite_vm` runs them over a text, all attempts side by side, `regex_lite_auto` makes a table of them that reads a character with one look, `regex_lite_class` puts the characters beyond ASCII into the few classes that the pattern tells apart, `regex_lite_lead` finds a text with which every match begins, `regex_lite_char` has the characters of UTF-8, `regex_lite_mark` goes through a match once more to see where its groups began and ended, `regex_lite_quick` does so with one way at a time where that takes few steps, `regex_lite_need` finds letters that every match has, `regex_lite_core` goes from one place where they stand to the next, `regex_lite_any` a few texts of which every match has one, `regex_lite_part` tells how the matches in a line and in the whole text go together, `regex_lite_just` tells which texts the pattern matches wherever they stand, and `regex_lite_swap` writes what stands for a match.

## Contracts

- **What a pattern means** is `regex_lite_re::m`: the pattern matches `s[i..j]`. It is the textbook's definition, one line for each kind of pattern, with no word of instructions, threads or an order of search. One or more times (`rounds`) is rounds that each take something, or a single one that takes nothing.
- **A match is one** (`found`): what `find_at` gives is a part of the text that the pattern matches.
- **No match is missed** (`found`, `free`): no match begins before the one given, and when none is given there is none. Only places where a character begins count, and the match given begins at one, or at `lo` itself. A byte that belongs to no character of UTF-8 is such a place (`regex_lite_char::amid`).
- **The walk** (`follows`): each `next` gives the first match from where the last one ended; after a match, an empty one at that very place is passed over and the first from the next character on is given.
- **The groups** (`caught`, `part_at`): what is given for a group lies in the match, and the group's own pattern matches it, by the same meaning `m`. Entry 0 is the match.
- **Letters that every match has** (`regex_lite_need::has`): `needle` gives a text that every match of the pattern has in it, so a text without it need not be searched. Its characters may be any, not ASCII only. When more is known that way, small letters stand in it for the capitals too (`fold`), as with `(?i)`. Of several such texts the one that is rarer in most texts is taken (`worth`): any choice is right, so that it is the best one is not stated.
- **A few texts of which every match has one** (`regex_lite_any::some`): for a pattern such as `USER|get`, in all of whose matches no one text is. `texts` gives what it takes for such a list and is without a contract, as are `both`, `copy`, `join` and `least`, which it is made with. `sure` looks at a list, whoever made it, and when it says yes, every match of the pattern has one of the texts (`kept`), so a text without all of them need not be searched (`nothing`).
- **Texts that are a match** (`regex_lite_just::given`): `gives` looks at a text and, when it says yes, the pattern matches in every text in which that one stands (`there`), in small letters and capitals when it was asked so, so the pattern need not be run there. It says yes to a text that is one way of the pattern, such as `get` for `USER|get`, and no to everything else, as for a pattern with `^` or `+`.
- **A text with which every match begins** (`regex_lite_lead::good`): `made` gives it when there is one, and whether it is all that a match is. The search goes to the next place where it stands, and it is proved that no match begins before (`led`). `gather`, which makes it, is without a contract: what it made is looked at afterwards (`follow`). So is `beats`, which says when to go by a text from the middle of the match instead.
- **A text that every match has, and the bytes that none has** (`regex_lite_core::good`): the search goes to the next place of the text and back from there to the last byte that no range of the pattern has, or to where it began. It is proved that no match begins before (`unheld`): it would reach the text, and so have that byte in it (`cleaned`).
- **A line and the text it is in** (`regex_lite_part`): for a pattern that looks at no place, what matches in a line matches in the text at the same place (`up`), and what matches in the text and lies in the line matches in the line (`down`). So a text with no match from some place on has no line with one (`free`), and the lines need not be searched one by one.
- **Classes of characters** (`regex_lite_class::cut`): where each class begins, such that every range of the pattern takes all of a class or none of it, so that one character stands for its class (`twin`). `cuts` makes them with `put`, which is without a contract, and gives them only when `is_cut` says so.
- **The pattern without its groups** (`regex_lite_bare`): a pattern with the marks of its groups taken out matches the same parts of a text (`same`). Both are laid out as instructions; a search goes through the ones without marks, and only `groups` through the others.
- **A pattern tied to the start of the text** (`pinned`) is looked for there only, which is proved to miss nothing (`nowhere`).

- **The table is checked, not trusted** (`regex_lite_auto::good`): `made` lays it out without a contract on how, and `is_good` looks at every state and every step of it against the instructions; a table that did not pass would not be used. What is found through a table that passed is the first match by the same meaning (`search`).
- **Two bytes side by side that every match has** (`regex_lite_duo::has`), for a pattern of which no text is known: a space and a digit for `\w+ \d+`. Each of the two lies in a band of ASCII characters. The search goes from one such place to the next, 32 bytes at once, and back from there to the last byte that no match has; it is proved that no match is passed over (`unheld`). `pick`, which proposes the two with `beside`, `better` and `span`, is without a contract: what it proposed is looked at afterwards (`is_had`).
- **All attempts at once** (`regex_lite_sweep`): a second table whose states hold the places of every attempt that is under way, the one that begins at this byte among them. `find` gives the beginning of the first line in which a match could be, and it is proved that no match begins before (`over`). It reads each byte once. This table is checked in the same way (`is_good`), and `sorted`, which helps to lay it out, is without a contract.
- **A pattern without its looks** (`regex_lite_loose::from`): where the pattern matches, this one does (`free`), so a text that has no match of it need not be searched.
- **Whether a line has a match, in one pass** (`regex_lite_edge`, `regex_lite_dash`), for a pattern with at most three kinds of looks. A state holds the places of all attempts under way; a second table gives the state after the looks that are true at the place, and `regex_lite_dash` has both steps in one number for each ASCII character. A pattern that begins with `^` is given up at the first place from which nothing goes on. `is_match` answers as `regex_lite::is_match` does (`hit`), and goes to it where the table does not tell. This table is looked at after it was made like the others (`is_good`): `grown`, `has_match`, `keep` and `kinds_of`, which lay it out, are without a contract.

How it is proved. The instructions have a meaning of their own, `acc`: within so many steps, this instruction at this place goes on to a match. The search is proved to answer that (`first`), the layout to have the pattern's meaning in both directions (`sound` and `whole`), and a match of `n` characters to take at most twice the number of instructions times `n` steps (`cost`, `load`), so that the count of steps never decides.

**Not proved, and left to the tests:**

- That a table is made at all, and not refused by `is_good`: without one the search is slower and right. So `visit`, `place` and `alike`, with which `made` lays it out, are without a contract.
- Which of the matches that begin at one place is given. It is the one that a search that goes back would find first, as in the origin. The contract says that it is one.
- Which round of a repetition a group is given of, and that a group without a place took no part: they are the origin's answers, the last round, by the tests.
- What is written for a match, the names of groups, and how the text put in is read: `replacen`, `replace_all`, `group_named`, `named`, `seen`, `same`, and in `regex_lite_swap` `expand`, `group`, `named`, `number`, `word` are without a contract on what they give. What they put in for a group is what `groups` gives.
- That the tree is what the text of the pattern says. The functions that read it promise only that they stay inside the text and go on, or, where they have no contract at all, nothing: `message`, `escape`, `marked`, `meta`, `again`, `copy`, `all_but`, `tidy`, `fold`, `join`, `joined`, `spelled`, `level`, `is_letter`, `pair`, `maybe`, `plus`, `star`, `repeat`, `empty`, `letter`, `dot`, `edge`, `perl`, `posix`, `plain`, `single`, `name_is`, `same_text`, `peek`, `peek_blanks`, `in_name`, `in_edge_name`, `is_char`, `is_space`, `wider` are without a contract for that reason. Nothing is taken from them on trust: `new` looks at the finished tree once more, whether its ranges are there and how many instructions it takes (`in_table`, `weigh`), and a wrong tree could only make a pattern mean something else.

**Proof cost** (the compiler of 2027-01-01, Z3 4.15.4): 657 definitions, 10,667 obligations, total rlimit 172,943,375, the largest single query 2,464,962.

**What the proof refuses.** Programs made by one wrong edit each (a comparison or a condition changed, a number, an index or an operator changed), drawn at random.

| Units | drawn | refused by the proof | proved, refused by the tests | proved, the tests pass |
| --- | --- | --- | --- | --- |
| all but the reader of patterns | 90 of 390 | 87 | 1 | 2 |
| `regex_lite_parse` | 60 of 1,114 | 15 | 41 | 4 |
| `regex_lite_mark`, `regex_lite_need`, `regex_lite_swap` | 60 of 345 | 46 | 13 | 1 |
| `regex_lite_need`, `regex_lite_bare`, `regex_lite_char` | 50, drawn again in 0.3.0 | 45 | 0 | 5 |
| `regex_lite_just` (0.5.0) | 20 of 105 | 20 | 0 | 0 |

The one is in `escape`, and the two begin a count at 1 that only bounds the work. The second line is what "left to the tests" means: three of four mistakes in reading a pattern are the tests' to find. When they were first counted the tests let 12 of the 60 pass; the cases for every character at every place were added for that. The 5 of the fourth line find fewer letters to look for first, and change no answer. In the third line the tests let 4 pass until a table of every ASCII character after `$1`, and patterns with sixteen groups, were added; the one left changes an argument that only the proof reads. The first two lines are those of version 0.1.0. The 4 of the second that still pass change no answer: two are estimates of a size that is looked at again later, two a comparison at a value that cannot matter.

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

Every match in a text of 393 kB in which words, dates and addresses are drawn at random, by a whole program, least of nine runs, in milliseconds.

| Pattern | matches | origin | this package | ratio |
| --- | --- | --- | --- | --- |
| `error` | 5,448 | 11.1 | 9.6 | 0.86 |
| `\d{4}-\d{2}-\d{2}` | 5,352 | 13.6 | 10.4 | 0.76 |
| `\w+` | 92,297 | 22.9 | 24.4 | 1.07 |
| `(?i)USER\|get` | 10,932 | 17.3 | 13.9 | 0.80 |
| `[가-힣]+` | 5,620 | 10.9 | 9.4 | 0.86 |
| `(?m)^.*html.*$` | 3,007 | 22.3 | 17.8 | 0.80 |
| `(\d+\.){3}\d+` | 5,465 | 15.7 | 12.6 | 0.80 |
| `\b\w{4}\b` | 21,794 | 16.7 | 16.6 | 0.99 |
| `zzz` | 0 | 10.3 | 13.7 | 1.33 |
| `(a\|b\|c\|d\|e)*f` | 0 | 29.0 | 47.3 | 1.63 |
| `^$` | 0 | 2.2 | 2.2 | 1.00 |

Version 0.2.0 took up to 1.3 times as long as 0.1.0 for patterns with groups, because a plain search went through the marks too, and up to 1.2 times for the others. Now one stack serves the whole search, and both are faster than 0.1.0 was.

The table is older than version 0.6.0, which has two more ways. A search with no attempt under way goes on to the next byte with which a match can begin (`Heads`), rather than begin an attempt at every character. And for a pattern that looks at no place (no `^`, `\b`), takes at most 1,024 instructions and comes to at most 64 states, the instructions an attempt can be at are laid out as states, with the next one for each ASCII character (`regex_lite_auto`). Attempts are followed through that table one after the other, each from the first place that the one before it has not settled. Where a character is not ASCII, or attempts go over the same bytes too often, the search goes on with the instructions from there, so the time stays proportional to the text. The program `sd` takes, in processor time as a multiple of the origin's, 2.7 for `error` in place of 18 and 3.2 for `(\w+)_(\w+)` in place of 9.3, and `ripgrep` 1.0 for `\d\d\d\d` in place of 8.7. These origins are built on the crate `regex`, not on `regex-lite`, and its `\d` and `\w` know every script; told to know ASCII only it is faster, and the last two are 3.7 and 3.6.

In version 0.7.0 the table has a column for each class of the characters beyond ASCII too, so a pattern for another script goes through it as well; a pattern that begins with a fixed text goes from one place where that text stands to the next; and the groups of a match are looked for with one way at a time, back to the last fork where it ends, before all ways are followed side by side. In the same measure as above: `error` 1.2, `(\w+)_(\w+)` 2.2, and in a Korean text `언어` 1.5 in place of 7.2 and `[가-힣]+` 0.8 in place of 1.8.

In version 0.8.0 a pattern such as `(\w+)_(\w+)` is looked for by the text that every match of it has: the search goes from one `_` to the next, and only back to the last byte that cannot be in a match. In the same measure `(\w+)_(\w+)` takes 1.2 in place of 2.2, `\w+\.\w+` 1.1 in place of 2.2, `.*error.*` 1.3 in place of 4.7. Version 0.7.0 passed over a byte from 128 to 191 that belongs to no character, as in the bytes `1`, 128, `A` for `\D`; the tests now have such texts.

In version 0.9.0 the search for where a match can begin looks at 32 bytes at once when those bytes lie close together, as digits do, and a single space is no longer a text to go by: it stands almost everywhere.

In version 0.10.0 the text to go by is the rarest that is known and not the longest: for `e.*q` the search goes from one `q` to the next, no longer from one `e` to the next. In the program `ripgrep` `e.*q` takes 14 ms in place of 88 in a text of 12.4 MB and `a.*Z` 7 in place of 52.

In version 0.11.0 a pattern of which no text is known is looked for by two bytes side by side that every match has, when they are rare enough. In the same program and text `\w+ \d+` takes 9 ms in place of 72 and `[a-z]+ [a-z]+ [a-z]+ [A-Z]` 27 in place of 81; the origin, held to ASCII, takes 8 and 31.

Every match with its groups, and the text with each replaced by `<$1>`, in a text of 390 kB:

| Pattern | origin | this package | ratio |
| --- | --- | --- | --- |
| `(\w+)` | 59.1 | 101.9 | 1.72 |
| `(\d{4})-(\d{2})-(\d{2})` | 34.2 | 28.9 | 0.85 |
| `(?m)^(.*)html(.*)$` | 48.8 | 80.9 | 1.66 |
| `(?:(\d+)\.){3}(\d+)` | 34.1 | 30.9 | 0.91 |
| `(?<k>\w)=(?<v>\d+)` | 38.2 | 28.3 | 0.74 |
| `(?s)(.*)` | 33.6 | 59.3 | 1.76 |
| `((\w)\|(\s))+` | 85.2 | 200.7 | 2.36 |

The time is proportional to the text: `(a*)*b`, `(a|aa)+$`, `(x+x+)+y` and `(?:a?){30}a{30}` on 20,000 and 40,000 of the same letter take tens of milliseconds at most.

## Tests

`gotgan test` builds `tests/driver.bmb` with the package and runs 5,049 cases: the 445 of the origin's `testdata` that its own runner uses for this crate (`tests/cases.txt`, written by `tests/reference/cases.py`), 139 on texts that are not UTF-8 (`tests/bytes.txt`, 120 of them drawn by `tests/reference/bytes.py`), and 4,465 whose expected output was computed by the origin (`tests/reference`, a Cargo project that is not part of the package): one pattern for each error, every ASCII character at each of 14 places where a pattern gives characters a meaning, the blanks of `(?x)`, every class over all of ASCII, 600 patterns and texts drawn at random, and for groups and replacing 400 drawn at random and every ASCII character next to `$1` and a name, and for both 500 drawn at random from the letters of several scripts, of one to four bytes, and classes that part them.
