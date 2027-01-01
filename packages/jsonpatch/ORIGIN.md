# Origin of the `jsonpatch` package

## Source

- Programs: `jsonpatch` and `jsondiff` of the Python package `jsonpatch` 1.49 (<https://github.com/stefankoegl/python-json-patch>), and `jsonpointer` of `jsonpointer` 3.13 (<https://github.com/stefankoegl/python-json-pointer>), read as published on PyPI.
- Files read: `jsonpatch_cli.py`, `bin/jsonpointer`.
- Licence of the origins: BSD-3-Clause, kept unchanged in [`LICENSE-BSD-3-Clause-jsonpatch`](LICENSE-BSD-3-Clause-jsonpatch) and [`LICENSE-BSD-3-Clause-jsonpointer`](LICENSE-BSD-3-Clause-jsonpointer). The port itself is under the repository's MIT licence.

## What was ported

One program does the work of the three, and one thing more.

| Origin (Python) | Port (BMB) |
| --- | --- |
| `jsonpatch [-i] [-b] ORIGINAL [PATCH]` | `jsonpatch [-i] [-b] DOCUMENT [PATCH]` |
| `jsondiff FILE1 FILE2` | `jsonpatch --diff FIRST SECOND` |
| `jsonpointer POINTER FILE..` | `jsonpatch --pointer POINTER FILE..` |
| none | `jsonpatch --query QUERY [--paths] FILE`: all that a JSONPath query selects, as a JSON array, or the normalized path to each, one to a line |

The patches, pointers and queries themselves are the work of the packages `json_patch` and `json_path`, and a file is changed by `rewrite_file`. Not ported: `--indent`, `--test-ops`, `--pointer-file`, `--continue-on-error`, `--version`.

The program ends with 0; with 1 when two documents differ or a pointer names nothing; with 2 when it could not do what was asked. With `-i` and an end of 2 the file holds what it held, or the message names the copy that does.

## Contracts

- **`jsonpatch_ask::named(d, t, p)`** gives the bytes that stand in the text for the value that the pointer names, or none, and then the pointer names nothing (`is_named`).
- **`jsonpatch_ask::chosen(q, d, t)`** gives an array (`is_array`): `[`, the text of each value selected, in order, with a comma between two, `]`, and nothing else. The values are all that the query selects, and no other (`json_path::is_found`).
- The patched document is what `json_patch::apply` promises: every operation done or none, and every byte outside of the places named as it was.

These functions have a contract without an `ensures`, for they read the command line, or read and write files: `jsonpatch_args::fits`, `jsonpatch_args::long`, `jsonpatch_args::read`, `jsonpatch_args::short`, `main::ask`, `main::at`, `main::change`, `main::compare`, `main::fail`, `main::numbered`, `main::point`, `main::stopped`, `main::text`, `main::whole`.

**Proof cost** (the compiler of 2027-01-01, Z3 4.15.4): 24 definitions, 70 obligations, total rlimit 876,468, the largest single query 227,727.

## What was changed, and why

- **What is not changed stays as it is written.** The origin reads the document and writes it anew: numbers, escapes, blanks and the order of repeated members change with it, and `1.50` becomes `1.5`. Here the bytes outside of the places that the patch names stand as they did, so that a change to a large file is small. There is no `--indent` for that reason, and `-u` is taken but asks for nothing.
- **The mark of UTF-8** before a document is passed over, as in the origin, and stands in a file that is changed in place as before; the origin takes it away.
- **A file is written in place**, with a copy beside it while it works (`NAME.jsonpatch-old`), where the origin renames a new file over it: see `rewrite_file`. Links to the file stay whole.
- **`-b` keeps the old file also when the patch changes nothing**, as the origin does.
- **`-` as the last token of a pointer** names no value and ends with 1. The origin stops with an error of Python, for it has an object there that it can not write.
- **A patch with a member twice** in one operation is refused (`json_patch`).

**What the proof refuses.** Of 40 programs made by one wrong edit each in the units beside `main` (`tools/mutants`), drawn at random, 33 are in the reading of the command line, which is not proved: the stored cases find them all. Of the 7 others the proof refuses 6, and 1 gives the same answers.

## Speed

Seconds, least of three runs, on a document of 4.7 MB with 40,000 objects. About 0.02 of the origin's time is Python's start.

| What | origin | this package |
| --- | --- | --- |
| a patch of 1 operation | 0.79 | 0.04 |
| a patch of 20 operations | 0.74 | 0.26 |
| the patch between two documents | 0.66 | 0.24 |
| a pointer | 0.10 | 0.02 |
| the query `$..tags[2]` | | 0.06 |

The time grows with the number of operations, for the text is read again after each.

## Tests

`gotgan test` builds `tests/driver.bmb` with the package and asks it for the cases of `tests/cases.txt`: command lines, and what pointers and queries give.

`tests/reference/files.py JSONPATCH` runs the program on files, 28 cases of what it writes, what it leaves and how it ends; then 408 runs in which one step of changing a file fails, all from one on fail, or the program is killed (`tools/reference/faults.py`), with and without `-b`. None left a file without the old or the new document whole in it or in a copy beside it.

`tests/reference/cases.py LIB JSONPATCH SEED COUNT` compares the program with the two Python modules: patches, pointers, and whether the patch between two documents leads from one to the other when the origin applies it. 27,000 questions drawn at random gave no different answer but for `-` above. Of the 80 cases of json-patch-tests that the origin carries one is not met, the one that the suite itself has disabled (`patch has two 'op' members`).
