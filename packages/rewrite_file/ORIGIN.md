# Origin of the `rewrite_file` package

## Source

- Two programs that change files: `sd` 1.0.0 (Rust, <https://github.com/chmln/sd>, commit `eb51bdf11e8bde87e9d983730209c7a147e39fb0`), `src/replacer/mod.rs`, whose `replace_file` writes the new text to a file beside the old one and renames it; and the option `--backup` of the Python program `jsonpatch` 1.49 (<https://github.com/stefankoegl/python-json-patch>), which leaves the old file under the name with `.orig` behind it.
- Licence of `sd`: MIT, kept unchanged in [`LICENSE-MIT-origin`](LICENSE-MIT-origin). No code of the second was taken. The port itself is under the repository's MIT licence.

It was a unit of the package `sd` and became a package when a second program, `jsonpatch`, needed it.

## What it does

| Function | What |
| --- | --- |
| `change(path, ending, old, new)` | puts `new` in the file, which holds `old`, and keeps a copy of `old` beside it while it works |
| `keep(path, ending, t)` | writes `t` to a file beside this one that stays |

**`change`** copies the old bytes to the name with `ending` behind it, reads the copy back, writes the file in place, reads that back too, and takes the copy away. The origin renames instead; the standard library can neither read nor set the mode of a file, and a file written in place keeps its mode, its owner and the links to it. At each step the old bytes stand whole in the file or in the copy. The answer says which of three things came of it: the file is changed; it is changed but this copy could not be taken away; it is not changed (`Failed`), and then `whole` says whether the file holds its old bytes, and if not the message names the copy that does. A file that has the copy's name already is not written over, and the change is refused: it may be what an earlier run that was cut off has left.

**`keep`** writes under the name with `.new` behind it first and renames that, so that an older copy stands whole until the new one does.

**What it does not do.** The copy has the mode of any new file: others may read there, while the program works, what they may not read in the file. Another program that reads the file at that moment may see half of it. Nothing is asked of the disk to write out what it holds in memory (`fsync`), so this is about a program that is cut off, not about a machine that loses its power.

## Contracts

None of the functions has a contract with an `ensures`, for the language has no model of the disk: `rewrite_file::back`, `rewrite_file::beside`, `rewrite_file::change`, `rewrite_file::holds`, `rewrite_file::keep`, `rewrite_file::left`, `rewrite_file::named`, `rewrite_file::refused`, `rewrite_file::said`, `rewrite_file::undone`. What is proved is that they end and do not fail on any input. What they are meant to keep is tested.

## Tests

`gotgan test` changes files of its own in a new directory under `/tmp` and compares what stands there after each step (`tests/cases.txt`).

`tests/reference/files.py DRIVER` lets the steps fail, with the driver that `gotgan test` has built. A library in front of the C library (`tools/reference/faults.py`) counts the calls that touch files: the call of a given number fails, or writes half and every call from there on fails, or the program is killed there. In 168 runs of `change` and 114 of `keep` the old bytes stood whole in the file or in the copy, or the new ones in the file; the program ended well only when all was done; and it named each file that it left.
