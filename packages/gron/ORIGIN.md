# Origin of the `gron` package

## Source

- Program: `gron` 0.7.1 (Go), "Make JSON greppable!". It writes each value of a JSON text on a line of its own behind the path to it, and with `--ungron` puts such lines together again.
- Repository: <https://github.com/tomnomnom/gron>, tag `v0.7.1`, read as the Go module `github.com/tomnomnom/gron@v0.7.1`.
- Files read: `main.go`, `statements.go`, `token.go`, `identifier.go`, `ungron.go`, `testdata/`.
- Licence of the origin: MIT, kept unchanged in [`LICENSE-MIT-origin`](LICENSE-MIT-origin). The port itself is under the repository's MIT licence.

## What was ported

| Origin (Go) | Port (BMB) |
| --- | --- |
| `gron`, `statementsFromJSON`, `statements.fill`, `Less` | `gron::flatten`, `gron_walk`, `gron_show` |
| `validIdentifier`, `quoteString` | `gron_name` |
| `ungron`, `lexStatement`, `ungronTokens` | `gron_back::gather`, `gron_read` |
| `recursiveMerge` and its kind | `gron_tree` |
| the command line | `main`: `-u`, `--ungron`, `-m`, `--monochrome`, a file or `-` |

Not ported: colours, addresses of the web as a source, `--stream`, `--json`, `--values`, `--no-sort`, `--version`.

## Contracts

- **`gron::flatten(t)`** gives lines for which `flat` holds. The input as UTF-8 (`std::utf8::mended`) is a JSON text. Each line tells a value that stands where the path of the line says (`placed`: the element of that number, or the value of a member whose name is what the line calls it), and a name without quotes is one that JavaScript allows (`bare`). Each element of an array and each member of an object has a line. A member is left out only if a later one of the same object has its name (`hidden`). The text is these lines and nothing else (`shows`), and each value is the one of the input, byte for byte or as another writing of the same string.
- **`gron_back::gather(t)`** gives a JSON text for which `sound` holds. The text is flattened again. Each given line is one of the lines of the text, or is overruled (`yields`) by another that speaks of the same value or of a part of it. Each line of the text is a given one, or says only that there is an array, an object or `null` (`fills`).

Both are made by code that promises little, and checked against the contract before they are given. If a check failed, the program would say so and write nothing; no text has been found for which that happens.

**Not proved, and left to the tests:** the order of the lines; that a text which is JSON is always answered; how a given line is split into its path and its value (the contract of `gather` speaks of the lines as they were understood, `Lines`); the layout of the gathered text. These functions have a contract without an `ensures` for that reason: `gron_back::all`, `gron_back::built`, `gron_back::joined`, `gron_back::paths`, `gron_back::skipped`, `gron_read::name`, `gron_read::quoted`, `gron_read::says`, `gron_read::short_json`, `gron_read::step`, `gron_read::value`, `gron_show::add_value`, `gron_show::again`, `gron_show::is_plain`, `gron_tree::begin`, `gron_tree::in_order`, `gron_tree::kind_of`, `gron_tree::line`, `gron_tree::next`, `gron_tree::write`, `gron_walk::places`, `main::at_line`, `main::flatten`, `main::gather`, `main::input`, `main::main`, `main::tell`, `main::usage`.

**Proof cost** (the compiler of 2027-01-01, Z3 4.15.4): 108 definitions, 948 obligations, total rlimit 7,966,164, the largest single query 500,745.

## What was changed, and why

Flattening:

- **Half of a surrogate pair** (`"\ud800"`) is kept as it was written. The origin writes U+FFFD for it, which loses what it was.
- **Text after the JSON text** is refused. The origin reads the first value and says nothing about the rest: of `01` it makes `json = 0;`.
- **Characters in names.** The origin asks the categories of the Unicode version of its Go; this package asks `unicode_ident` (Unicode 18). Of the characters up to U+3FFFF, 12,858 may begin a name without quotes here and not in the origin that was compared (most are newer ones), and 22 the other way round, such as U+0E33.
- **A string without a backslash** is written as it came. The origin writes each string anew, so it escapes U+2028 and the character 127 where the input had them plain. Where both escape a control character, the origin writes `\u001F` and this package `\u001f`.

Gathering:

- **The later line counts** also when the earlier one is a number, `true` or `false`. The origin refuses two such lines with "unexpected data type for merge".
- **A line of a single word** is refused. The origin passes over it in silence. It also takes ` = 1;` for a line; here it is none.
- **A number** ends at a blank or the `;`, and must be one: the origin makes 1 of `1 2`.
- **An array** has at most 100,000,001 elements, so that one line can not ask for all memory.

**What the proof refuses.** Of 36 programs made by one wrong edit each, drawn at random, the proof refuses 28. Of the 8 left, 3 give the same answers and the stored cases find 5: these read a line wrongly, or give no answer where there is one.

## Speed

Seconds, least of three runs, on a list of 20,000 records (4.3 MB, 7.8 MB as lines):

| | origin | this package |
| --- | --- | --- |
| flatten | 0.97 | 0.13 |
| gather | not measured: it took more than 12 GB of memory | 0.86 |
| gather, the first 2,000 records | 1.20 | 0.09 |

The time includes the check of what is written.

## Tests

`gotgan test` builds `tests/driver.bmb` with the package. `tests/reference.txt` holds what the origin writes for its own test data and for 1,000 texts drawn at random (`tests/reference/cases.py`). `tests/cases.txt` holds the texts where this package does otherwise on purpose.

Beyond the stored cases, 4,500 random texts were flattened and 8,300 random sets of lines gathered by both programs. The only differences were those named above.
