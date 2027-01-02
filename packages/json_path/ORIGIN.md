# Origin of the `json_path` package

## Source

- Crate: `serde_json_path` 0.7.2 with `serde_json_path_core` 0.2.2 (crates.io), "A query engine for serde_json::Value using the JSONPath query language".
- Repository: <https://github.com/hiltontj/serde_json_path>, commit `66283b5e2fa9d099439882c6afba395d5de7b9f3` (from the crate's `.cargo_vcs_info.json`).
- Files read: `src/parser/`, and of the core `src/spec/`; for what a query means, RFC 9535 itself.
- Licence of the origin: MIT; its text is kept unchanged in [`LICENSE-MIT-origin`](LICENSE-MIT-origin). The port itself is under the repository's MIT licence.

## What was ported

| Origin | Port |
| --- | --- |
| `JsonPath::parse` | `json_path_parse::read` |
| `JsonPath::query` | `json_path::find`, which gives nodes of a `std::json::Doc` |
| `query_located`, `NormalizedPath` | `json_path::paths` |
| `length`, `count`, `value`, `match`, `search` | the same |

A program reads the query once and the text with `std::json::parse`, and calls `find` with both. `d.start(x)` and `d.end(x)` say where value x stands in the text.

## Contracts

- **`json_path::find(q, d, t)`** gives exactly the values that the query selects (`is_found`): each node that it gives is selected, and each node of the text that is selected is among them. What "selected" means is written as in RFC 9535 and is short: the empty query selects the whole value (`reach`), one segment more selects what one of its selectors picks out of a value that the others select, or with `..` out of one that stands in such a value. A selector picks (`picks`) every member or element for `*`, the members of a name, the element of a number also counted from the end, and the elements of a slice by the bounds of section 2.3.4.2.2 (`has`).
- **What a filter says is not part of the contract.** `find` gives the answers of the filters with the result (`kept`), and the statement above holds for those answers.

- **How a filter compares two values** (`json_path_order::stand_as`) is stated: values of two kinds have no order, numbers stand by their value, texts by their bytes, and arrays and objects are the same or not. So are what each of the six operators asks of that (`meets`) and how long a value is (`is_length`). What the filter as a whole answers is not.

**Not proved.** The order of the result and how often a value stands in it are those of RFC 9535 when the walk through the text and the definition above agree, which `find` looks at each time; should they not, it gives the selected values in the order of the text. No query is known for which this happens. That `json_path_parse::read` reads what the grammar says, what a filter answers, and that `paths` names the place are tested. These have a contract without an `ensures`: `json_path::is_filter`, `json_path::path`, `json_path::paths`, `json_path::quote`, `json_path::step`, `json_path_order::hex`, `json_path_order::fits`, `json_path_order::number`, `json_path_order::pattern`, `json_path_order::text`, `json_path_parse::add`, `json_path_parse::all`, `json_path_parse::any`, `json_path_parse::at`, `json_path_parse::basic`, `json_path_parse::blanks`, `json_path_parse::bound`, `json_path_parse::brackets`, `json_path_parse::call`, `json_path_parse::digits`, `json_path_parse::hex4`, `json_path_parse::int`, `json_path_parse::is_single`, `json_path_parse::is_value`, `json_path_parse::literal`, `json_path_parse::moved`, `json_path_parse::name`, `json_path_parse::needs`, `json_path_parse::next`, `json_path_parse::number`, `json_path_parse::operand`, `json_path_parse::operator`, `json_path_parse::path`, `json_path_parse::selector`, `json_path_parse::string`, `json_path_parse::takes`, `json_path_parse::unicode`, `json_path_walk::given`, `json_path_walk::holds`, `json_path_walk::value`.

**Proof cost** (the compiler of 2027-01-01, Z3 4.15.4): 77 definitions, 758 obligations, total rlimit 4,275,832, the largest single query 501,833.

## What was changed, and why

- **Blanks before `..`** are taken, as the grammar has it; the origin refuses them. It also refuses `\ud83d\ude00` with the first half in small letters.
- **Two sides that are both nothing** are equal, and so hold under `<=` and `>=` (RFC 9535, section 2.3.5.2.2). The origin says no.
- **Arrays and objects under `>`** never hold. The origin says yes for two that differ.
- **A number below 0 in a query for one value** in a filter (`@[-1]`) counts from the end. The origin finds nothing there.
- **Several members of one name** are all selected; the origin's tree has only the last. In a comparison the last counts.
- **Numbers are compared as they are written**, as decimals of any length, and not after rounding to 64 bits.
- **Categories of characters in a pattern** (`\p{Lu}`, `\P{L}`, RFC 9485) are written out as ranges for `regex_lite`, which has no tables of Unicode, by the package `unicode_category` (Unicode 16.0).
- **Normalized paths** have their quotes, backslashes and control characters escaped (section 2.7); the origin writes them as they are.
- **Brackets in brackets.** A query may be nested about 140 brackets or 330 parentheses deep, and is read in one pass. The origin reads each filter again for every way it could go on, so that its time doubles and more with each level: a query of 400 bytes, 100 filters one in the other, was not read in 100 seconds.

## What was left out

Functions that a program adds itself, and the query written out again as a text.

**What the proof refuses.** Of 40 programs made by one wrong edit each (`tools/mutants`), drawn at random, the proof refuses 20 and the stored cases find 16 more. The 4 left give the same answers to every question.

## Tests

`tests/cases.txt` holds the names that a normalized path escapes, where the origin does otherwise. `tests/reference.txt` holds what the origin answers to 960 questions: every way to compare two values, lengths, escapes, every category of characters in a pattern, and queries drawn from the grammar over small documents, half of which select something (`tests/reference/cases.py --store`).

Beyond these:

- The compliance suite of RFC 9535 (`cts.json`, 687 cases): the 683 that the form of the questions can carry are all as the suite has them, values and paths, and every wrong query is refused. Of the origin 14 are not, all in how a path is written.
- 100,000 queries drawn the same way, of which about 31,000 select something: the answers differ only where this list says so.

## Speed

Five times with a document of 704 kB, least of three runs, both asked through the same form of questions, in seconds, origin first: `$.k5.n` 0.09 and 0.07, `$.*.l[2]` 0.10 and 0.10, `$..n` 0.12 and 0.09, `$[?@.n>5990].name` 0.10 and 0.07, `$[?match(@.name,'n[0-9]+7')].n` 0.56 and 0.14. Nearly all of it is the reading of the document; the pattern is made ready once for each value in both.
