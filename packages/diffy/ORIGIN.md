# Origin of the `diffy` package

## Source

- Crate: `diffy` 0.4.2 (crates.io), "Tools for finding and manipulating differences between files".
- Repository: <https://github.com/bmwill/diffy>, commit `4813ce76ff097eea79e6071754184d4909c42ac0` (from the crate's `.cargo_vcs_info.json`).
- Files read: `src/apply.rs`, `src/patch/mod.rs`, `src/patch/parse.rs`, `src/patch/format.rs`, `src/diff/mod.rs`, `src/utils.rs`.
- Licence of the origin: MIT OR Apache-2.0; the MIT text is kept unchanged in [`LICENSE-MIT-origin`](LICENSE-MIT-origin). The port itself is under the repository's MIT licence.

## What was ported

| Origin | Port |
| --- | --- |
| `Patch::from_str`, `from_bytes` | `read`; the names of the files with `name` |
| `apply`, `apply_bytes` | `apply` |
| `create_patch` | `make`, over the package `similar` |

A program that is given a patch calls `read` with its text and `apply` with the old text, the patch's text and what was read.

## Contracts

- **`read(p)`**, when it gives a patch, gives the patch that `p` is (`reads`). Every line of `p` is in `rows`, in its order, from the first byte to the last; each is what its first bytes say; the text it holds is the rest of the line, without the newline where the next line notes that there is none. Each hunk has the numbers that its head says in decimal, as many old and new lines as it says, and ends where the next begins (`hunked`).
- **`apply(a, p, m)`** gives `a` with the patch applied (`applied`). Every line of the patch is done, in its order: one that stays is a whole line of `a` and of the result at that place, one that is taken out is a whole line of `a`, one that is put in stands in the result. What lies between the hunks and behind the last is the same bytes in both. `Err` says which hunk stopped it, and that this hunk fits at no line behind the one before it (`stuck`).
- **`make(a, b, radius)`** gives a patch that, read and applied to `a` as above, is `b`. It is read and applied before it is given.

**Not proved.** Of two places where a hunk fits, `apply` takes the one nearest to where its head puts it, and that is tested, not stated. `Err` of `read` promises nothing of the line that it names, and `None` of `make` nothing at all; no two texts are known for which it is given. These have a contract without an `ensures`: `diffy::hunks_of`, `diffy::lines_of`, `diffy::name`, `diffy::opens`, `diffy::rows_of`. What they make is looked at again, or is a name, or only says where the search begins.

**Proof cost** (the compiler of 2027-01-01, Z3 4.15.4): 44 definitions, 704 obligations, total rlimit 10,203,404, the largest single query 503,492.

## What was changed, and why

- **Hunks are applied in their order.** The origin looks for a place for a hunk also before those already applied, and only refuses lines that came from the patch. Here each hunk stands behind the one before, as `patch` of GNU has it. No difference was seen in what was compared.
- **A number with `+` before it** (`@@ -+1 +1 @@`) is refused; the origin reads it, because Rust's `parse` does. So is a number above 10^15.
- **The text of a patch that `make` writes** can differ from the origin's, since `similar` does not move changes up and down to join them. Both make the same new text.

## What was left out

`reverse`, `merge`, colours, and the options of the writer.

**What the proof refuses.** Of 40 programs made by one wrong edit each, drawn at random (`tools/mutants`), the proof refuses 30. Of the 10 left the stored cases find 8, all in what the contracts leave open: the functions named above, and patches refused that could be read (`Err` promises nothing). 2 give the same answers.

## Tests

`tests/reference.txt` holds what the origin answers to 258 patches, each read and applied: those of its own tests, the ends of what it reads, and patches between random texts of up to 30 lines, a third of them with a line or a number changed, and 2 in 5 applied to a text that is not the one they were made from (`tests/reference/cases.py --store`).

Beyond these, 30,000 patches drawn the same way were read and applied by both: no answer differed. Of 30,000 pairs of texts, the port's patch applied by the origin gives the second text, and the origin's applied by the port.

## Speed

Twenty times with a text of 935 kB and a patch of 300 changed lines, least of three runs, both asked through the same form of questions, in seconds: to read the patch and apply it 0.10 (origin) and 0.17 (this package), of which 0.06 and 0.11 go to taking the question apart; to make the patch 0.25 and 0.50.
