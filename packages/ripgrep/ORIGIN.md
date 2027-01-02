# Origin of the `ripgrep` package

## Source

- Program: `ripgrep` 16.0.0 (crates.io), "a line-oriented search tool that recursively searches the current directory for a regex pattern".
- Repository: <https://github.com/BurntSushi/ripgrep>, commit `669cb4c755db20b26c3af3d923c042ae224c7496`.
- It was written from what the origin answers and from its `--help`, not from its source.
- Licence of the origin: `Unlicense OR MIT`. The two texts are kept unchanged in [`UNLICENSE-origin`](UNLICENSE-origin) and [`LICENSE-MIT-origin`](LICENSE-MIT-origin). The port itself is under the repository's MIT licence.

## What it is

```text
rg [OPTIONS] PATTERN [PATH ...]
rg [OPTIONS] -e PATTERN ... [PATH ...]
rg --files [PATH ...]
```

It writes the lines that a pattern matches: of files, of every file below a directory, or of standard input, for `-` or when no path is given. It is a small part of the origin: `-e -F -i -s -S -w -x -v -c --count-matches -o -l --files-without-match -q -n -N -H -I -m -A -B -C -a -. -g -r --no-ignore --files`, each with its long name. It ends with 0 when there was a match, with 1 when there was none and with 2 when something was not read.

It is made of the packages `regex_lite`, `aho_corasick`, `glob`, `ignore`, `lexopt` and `memchr`.

## What is proved

**Which lines** (`ripgrep::choose`). Each line that is given is a line of the text, with its number, in order (`right`), and some pattern matches a part of it, by the meaning of patterns that `regex_lite` states; with `-v` no match begins in it. Every line before the end of the last one given is among them or is not wanted (`done`), and so is every line of the text when there were fewer than `-m` asks for. So nothing is left out without a word.

**Lines that are passed over unread** (`ripgrep_sieve`). When every match of the pattern has some text in it (`regex_lite_need`), that text is looked for first, in the whole text at once, and the lines before the one that has it are passed over. With `-i` or `(?i)` it is looked for in small letters and capitals (`ripgrep_fold::next`, which gives the first place, or none only when there is none). It is proved that no match lies in the lines passed over (`lacking`, `pass`), so what is said above holds with and without it.

When no one text is in every match, as with `USER|get` or with several patterns, a few texts are looked for at once, one of which each match must have (`ripgrep_many`, with `regex_lite_any` and the package `aho_corasick`). The same is proved of the lines that are passed over then. This is done with up to 10,000 texts. Up to six texts are looked for one by one, in a window that grows (`ripgrep_few::nearest`), more of them all at once.

**All lines at once** (`ripgrep_open`). One pattern that looks at no place (`^`, `$`, `\b`) and has no end of a line in what it matches is looked for in the whole text, not in one line after the other. The lines before the one where the match begins have none (`lacks`), and when the match ends in that line the line has one (`tells`). Both rest on `regex_lite_part`. It is not done where every match has a text of three bytes or more in it: going from one such text to the next, as above, passes over more. A pattern that could go past the end of a line is still looked for line by line, since a search for it could run to the end of the text from every line.

**On through the lines** (`ripgrep_scan`). For one pattern that looks at places, a table with a number for each state, the character before and the byte goes on over the ends of lines, and a line that it passes over has no match (`bare`). It stops where a line may have one, and at a character that is not ASCII; that line is then looked at by itself. Four pieces of the text, each from the beginning of a line on, are read at once (`four`).

**Lines that are given without running the pattern** (`ripgrep_many::tells`). Where the text that was found is itself a way of the pattern (`regex_lite_just`), as with `error`, `(?i)error` or `USER|get`, the line has a match and the pattern is not run over it. It is proved that the pattern matches there (`told`). This is done with up to 200 texts.

**A text read in pieces** (`ripgrep_text::piece`, `apart`). Standard input is searched as it comes, in pieces that end with a line (`lines_end`), unless lines around the chosen ones are asked for. What is proved of `choose` holds of each piece, and it is proved that a text cut after the end of a line has the lines of its two parts: each begins, ends and is numbered there as in the whole. That `main::input` gives the pieces in order and leaves none out is not stated; the tests search every text whole and in pieces.

Every index, sum and call of the program is within its bounds, whatever the files and the arguments are, and every loop ends.

**Not proved, and left to the tests:** how the page looks (the names, the numbers, the lines around, the `--` between groups, what `-r` puts in), the reading of the command line, and which files a walk visits. These functions have a contract without an `ensures` for that reason: `main::bare`, `main::below`, `main::file`, `main::flush`, `main::from_here`, `main::input`, `main::is_dir`, `main::listing`, `main::piece`, `main::quiet`, `main::run`, `main::some`, `main::start`, `main::top`, `main::walk`, `ripgrep_args::bare`, `ripgrep_args::letter`, `ripgrep_args::letters`, `ripgrep_args::long`, `ripgrep_args::placed`, `ripgrep_args::read`, `ripgrep_args::set`, `ripgrep_args::take`, `ripgrep_args::valued`, `ripgrep_find::again`, `ripgrep_open::roams`, `ripgrep_find::around`, `ripgrep_find::breaks`, `ripgrep_find::folds`, `ripgrep_find::has`, `ripgrep_find::digit`, `ripgrep_find::keeps`, `ripgrep_find::most`, `ripgrep_find::text`, `ripgrep_find::twice`, `ripgrep_find::wrong`, `ripgrep_show::each`, `ripgrep_show::head`, `ripgrep_show::line`, `ripgrep_show::lines`, `ripgrep_show::one`, `ripgrep_show::total`, `ripgrep_skip::full`, `ripgrep_skip::here`, `ripgrep_skip::join`, `ripgrep_skip::none`, `ripgrep_skip::said`, `ripgrep_skip::there`, `ripgrep_skip::up`, `ripgrep_skip::upto`, `ripgrep_skip::verdict`, `ripgrep_swap::bytes`, `ripgrep_swap::named`, `ripgrep_swap::expand`, `ripgrep_swap::group`, `ripgrep_swap::groups`, `ripgrep_swap::none`, `ripgrep_swap::put`, `ripgrep_text::begin`, `ripgrep_text::binary`, `ripgrep_text::counted`, `ripgrep_text::finish`, `ripgrep_text::first`, `ripgrep_text::lines_of`, `ripgrep_text::number`, `ripgrep_text::parts`, `ripgrep_text::path`, `ripgrep_text::piece`, `ripgrep_text::shown`, `ripgrep_text::take`.

**Proof cost** (the compiler of 2027-01-01, Z3 4.15.4): 243 definitions, 2,910 obligations, total rlimit 74,444,126, the largest single query 503,750.

**What the proof refuses.** Programs made by one wrong edit each (a comparison or a condition changed, a number, an index or an operator changed).

| Units | programs | refused by the proof | proved, refused by the tests | proved, the tests pass |
| --- | --- | --- | --- | --- |
| `ripgrep` | 24, which is all | 24 | 0 | 0 |
| the others but `main` | 90 of 521, drawn at random | 34 | 49 | 7 |
| `ripgrep_sieve`, `ripgrep_swap`, `ripgrep_find` | 60 of 391, drawn at random | 34 | 23 | 3 |
| `ripgrep_skip` | 40 of 117, drawn at random | 28 | 9 | 3 |
| `ripgrep_fold`, `ripgrep_sieve` | 40 of 81, drawn at random in 0.4.0 | 34 | 0 | 6 |
| `ripgrep_many`, `regex_lite_any` (0.5.0) | 30 of 157, drawn at random | 21 | 0 | 9 |
| `ripgrep_many`, `ripgrep_sieve` (0.6.0) | 30 of 132, drawn at random | 20 | 0 | 10 |

The first two lines are those of version 0.1.0, the third of 0.2.0. The 7 and the 3 after them give the same answers. The last 6, 9 and 10 look for fewer letters, or for others, go by another byte of them, or run the pattern where it need not be run, and change no answer. Of the 3 of `ripgrep_skip`, one does not either, and two are in what looks at the disk, which the stored tests do not do; `tests/reference/walks.py` refuses them. So what the lines are is the proof's to keep, and how they look is the tests'. When they were first counted the tests let 18 of 90 pass; cases for `-g`, `-S`, and `-m` with lines around were added for that, and in version 0.2.0 for `\x41` under `-S`.

## Differences from the origin

- A pattern is one of `regex_lite`: `\w`, `\d`, `\s`, `\b` and `-i` know the letters of ASCII only, where the origin knows those of every script, and there is no `\p{..}`.
- What `.gitignore`, `.ignore` and `.rgignore` leave out is passed over as in the origin, by the rules of the package `ignore`. The user's own file of git (`core.excludesFile`) and `.git/info/exclude` are not read. The directories above are found by the variable `PWD`; when it is not set, their files are not read.
- `-u`, and the options that turn off only some of those files, are not there.
- The files of a directory come in the order of their names, as with the origin's `--sort path`. The origin has no fixed order without it.
- Without a path standard input is read. The origin looks at what standard input is, and may search the directory instead.
- A file with a zero byte is passed over in a walk, wherever the byte is. The origin writes the matches that it finds before it comes to one.
- A walk of a directory above the one the program runs in, given by its whole name: the origin's `-g` does not speak of the directories between the two, and this program's does.
- `-g` does not take `{a,b}` or a name that ends in `/`, and says so.
- With `-v`, `-o` does nothing. The origin then writes the matches of the lines around the others.
- An empty match stands between two characters, and there is one at the end of each line. The origin has them between the bytes of a character too, and none at the end of a last line that has no line end.
- With `-v`, `-m` and lines around together the origin writes other lines after the last one, or stops with a panic. This program writes them as it does without `-v`.
- A pattern with `\n` in it is refused, but for one in a class such as `[^\n]` or `[^a\n]` that has no other `[` before it. The origin also takes `[a\n]`, `a|\n` and `[^[:alpha:]\n]`. Until version 0.10.0 `[^\n]` was refused too.
- A pattern of `(?x)` may end in a comment. The origin refuses it.
- A byte that is not UTF-8 is a character of its own, which `.` and `[^a]` match. The origin matches no such byte.
- The words of an error are not the origin's.

There is no other difference: 24,000 command lines drawn at random over small directories and standard input give the same bytes and the same end (`tests/reference/compare.py`).

## Speed

The lines of a text of 2.4 MB in 40,000 lines, by the whole program, least of nine runs, in milliseconds.

| Pattern | origin | this program | ratio |
| --- | --- | --- | --- |
| `error` | 4.5 | 6.6 | 1.5 |
| `zzz` | 2.5 | 3.1 | 1.2 |
| `\d{4}-\d\d-\d\d` | 11.1 | 27.0 | 2.4 |
| `^GET.*html$` | 4.7 | 12.4 | 2.6 |
| `(?i)USER x` | 6.2 | 6.7 | 1.1 |
| `(?i)error` | 5.9 | 7.6 | 1.3 |
| `한글` | 4.5 | 6.5 | 1.5 |
| `USER\|get` | 2.8 | 3.1 | 1.1 |
| `(USER\|get) [a-z]+` | 2.8 | 3.0 | 1.1 |
| `Sherlock\|Moriarty\|Watson\|Irene` | 2.6 | 7.6 | 2.9 |
| `error\|warn\|index` | 6.2 | 9.7 | 1.5 |
| `USER` and `get`, two patterns | 2.6 | 3.0 | 1.2 |

The time is proportional to the text. Both look for the letters that a pattern must have in the whole text before they look at a line: in version 0.1.0, which did not, `zzz` took 50 ms and `error` 44. Until version 0.4.0 it did not do so with `-i`, or for letters that are not ASCII: `(?i)USER x` took 61 ms. A text looked for in both cases is at most 64 bytes long, which bounds what is compared at each place. Until version 0.5.0 a pattern of several words was looked for line by line: `USER|get` took 65 ms, and 100 words 2.4 seconds, which now take 9 ms. Until version 0.6.0 the pattern was run over every line in which its text stood: `error` took 20 ms, `(?i)error` 22 and `error|warn|index` 42. Where the words begin with more than three different letters, the origin looks for them with vector instructions and this program goes through a table, one byte after the other.

In version 0.7.0 the ends of lines are counted many at a time and the patterns are followed through the table of `regex_lite` 0.6.0. In a text of 12.4 MB, processor time as a multiple of the origin's (`ripgrep` 14.1.0, one thread), before and after: `error` 3.2 and 2.0, `[A-Z]+_[a-z]+` 3.6 and 0.9, `\d\d\d\d` 8.7 and 1.0, `fn \w+\(` 2.3 and 1.1, `USER|get` 3.3 and 2.2. Of these the origin does more for `\d` and `\w`, which know every script there: told to know ASCII only (`(?-u)`) it is faster, and the multiples are 3.6 and 2.4. With `-i` or `(?i)` two bytes of the text are looked for at once, 32 places at a time: `(?i)error` 5.4 and 1.6.

In version 0.8.0 a few words are looked for with vector instructions, each by itself: `USER|get` 1.8 in place of 2.2, and `언어|도구` in a Korean text 1.5 in place of 2.7. What is left for a single word is the reading of the file: the origin maps it into memory, and this program copies it.

In version 0.9.0 standard input is searched as it comes, the ends of lines are counted only when numbers are asked for, and what the patterns have in common is worked out once, not for each file. The same 12.4 MB from standard input: a word that is not there 1.05 (the origin does not map standard input). A walk over 2,170 small files, with the compiler that reads a file at once: 0.6 to 1.0, where version 0.8.0 took 0.9 to 1.5.

In version 0.10.0 a pattern is looked for in all lines at once. In the same measure `\d\d\d\d` takes 13 ms in place of 36, `[A-Z]+_[a-z]+` 14 in place of 26 and `\w+ \w+ \w+e` 70 in place of 95. The origin's `\d` and `\w` know every script and these only ASCII. With the origin held to ASCII too, `(?-u)`, the ratios are 1.4, 0.5 and 2.1. The last is the widest that is known: this program follows one attempt after the other, where the origin follows all of them in one pass.

In version 0.11.0 a pattern that can begin almost everywhere and has no text to go by is first looked for with all attempts at once (`regex_lite_sweep`), which gives the line where the search goes on. `\w+ \w+ \w+e` takes 56 ms in place of 69, 1.7 of the origin held to ASCII (33). For the other patterns that were measured one attempt after the other is quicker, and `roams` keeps to that.

In version 0.12.0 a pattern such as `\w+ \d+` is looked for by the two bytes that stand side by side in every match, a space and a digit: 9 ms in place of 72, 1.1 of the origin held to ASCII.

In version 0.13.0 a pattern that looks at places (`^`, `$`, `\b`, `-w`, `-x`) is looked for without its looks first, in all lines at once, and whether a line that is left has a match is told by a table that reads each byte once (`regex_lite_dash`). Passing over lines is given up for a while where it passes over few. Until then each such line went through the instructions one after the other. In the 12.4 MB, in milliseconds, before, now, and the origin held to ASCII:

| Pattern | before | now | origin |
| --- | --- | --- | --- |
| `\w+ \d+$` | 104 | 13 | 8 |
| `^[a-z]+ \d` | 62 | 13 | 8 |
| `\b[A-Z]\d+\b` | 78 | 13 | 34 |
| `-w if` | 17 | 14 | 8 |
| `[a-z]+ing\b` | 25 | 18 | 10 |
| `-w \d+` | 72 | 36 | 18 |
| `-w [a-z]+_[a-z]+` | 95 | 43 | 21 |
| `.* .*\d$` | 183 | 62 | 33 |
| `^\s*\d+$` | 163 | 41 | 22 |
| `-x \w+` | 56 | 30 | 13 |
| `^\w+ \w+$` | 65 | 33 | 13 |

In version 0.14.0 the lines that may have a match are looked for without stopping at the ends of the others (`ripgrep_scan`): the table gives one number for each byte, the line feed among them, and goes on until a line has to be looked at. Since every line begins afresh, four pieces of the text are read at once, so the processor does not wait for the number of one byte before it reads the next of another piece. It is proved that no line that was passed over has a match. In the same measure, with the origin held to ASCII (now, origin): `-w \d+` 26 and 17, `-w [a-z]+_[a-z]+` 40 and 25, `^\s*\d+$` 26 and 22, `.* .*\d$` 33 and 33, `-x \w+` 27 and 14, `;$` 39 and 22. A line with a character that is not ASCII is still looked at by itself.

## Tests

`gotgan test` builds `tests/driver.bmb` with the package and runs 4,592 cases, whose expected output the origin wrote (`tests/reference/cases.py`): every option on standard input, each text searched whole and in eight ways of cutting it, `-r` with every ASCII character next to a group's number and name, options alone and with others drawn at random, pairs of patterns under `-S`, which files of a directory `-g` and `-.` let through, words in both cases and of other scripts, several words at once, in one pattern or in several, patterns that can begin almost everywhere, and patterns that look at places. Trees with files of ignore rules in them are given as texts. The walk itself is compared by `tests/reference/walks.py` (3,600 walks of directories drawn at random) and `tests/reference/compare.py`, which need the origin and are not part of `gotgan test`.
