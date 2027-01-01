# Origin of the `json_patch` package

## Source

- Crate: `json-patch` 6.0.0 (crates.io), "RFC 6902, JavaScript Object Notation (JSON) Patch".
- Repository: <https://github.com/idubrov/json-patch>, commit `a07122dbf1bc09e789d839b1a87027128ebd989f` (from the crate's `.cargo_vcs_info.json`).
- Files read: `src/lib.rs`, `src/diff.rs`; of pointers, RFC 6901 itself and not the crate `jsonptr`.
- Licence of the origin: MIT OR Apache-2.0; both texts are kept unchanged in [`LICENSE-MIT-origin`](LICENSE-MIT-origin) and [`LICENSE-APACHE-origin`](LICENSE-APACHE-origin). The port itself is under the repository's MIT licence.

## What was ported

| Origin | Port |
| --- | --- |
| `patch`, over a `serde_json::Value` | `json_patch::apply`, from text to text |
| `diff` | `json_patch_diff::make` |
| `jsonptr::Pointer`'s `resolve` | `json_patch_pointer::find` |
| `==` of two `Value` | `json_patch_same::same` |

The origin reads the whole document into a tree, changes the tree and writes it out. Here the text itself is changed: what no operation names keeps its bytes, also its blanks, the form of its numbers and the order of its members.

## Contracts

- **`json_patch_pointer::find(d, t, p, e)`** gives the value that the pointer names (`names_one`): token by token, the last member of that name, compared with its escapes read on both sides, or the element of that index, which has no zero before it. It gives none exactly when the pointer names nothing.
- **`json_patch::add`, `replace`, `remove`** give the edit that RFC 6902 §4.1 to §4.3 describe for the value that the pointer names (`added`, `replaced`, `removed`): which bytes go, and whether a comma and a name are put before the value or a comma after it. The place is stated by `find`'s own specification.
- **`json_patch_edit::make(t, e, v)`** gives the text before the edit, what it puts in, and the text behind it, byte for byte (`made`).
- **`json_patch::apply(t, q)`**, when it gives a text, gives one that is JSON (`std::json::text_is`). Each step is read again before the next, so this is looked at and not only derived.

**Not proved.** That `apply` does the operations one after the other, and all of them, follows from the code and is tested: its contract does not say which edits led to the result. `Err` promises nothing, neither of its number nor of its reason. Nor is it stated that `json_patch_same::same` is the equality of JSON values, which is what `test` asks; and that the patch of `json_patch_diff::make` leads to the second document is not in its contract, but it is applied and compared before it is given. These have a contract without an `ensures`: `json_patch::carry`, `json_patch::change`, `json_patch::fails`, `json_patch::is_inside`, `json_patch::is_word`, `json_patch::kind_of`, `json_patch::more`, `json_patch::pointer`, `json_patch::take`, `json_patch_diff::arrays`, `json_patch_diff::is_same`, `json_patch_diff::make`, `json_patch_diff::numbered`, `json_patch_diff::objects`, `json_patch_diff::part`, `json_patch_diff::say`, `json_patch_diff::under`, `json_patch_diff::walk`, `json_patch_same::members`, `json_patch_same::number`, `json_patch_same::open`, `json_patch_same::pairs`, `json_patch_same::same`, `json_patch_same::same_number`, `json_patch_same::same_text`.

**Proof cost** (the compiler of 2027-01-01, Z3 4.15.4): 59 definitions, 773 obligations, total rlimit 5,815,474, the largest single query 480,503.

## What was changed, and why

- **Numbers are compared as they are written**, as decimals of any length: `1`, `1.0` and `10e-1` are the same, 0.1 and 0.10000000000000000001 are not. The origin compares them after rounding to 64 bits, and it refuses a document with a number like `1e999`, which here is passed on.
- **Several members of one name.** Both take the last. The origin's tree has lost the others; here they stay in the text until something removes or replaces the name, and `remove` takes all of them.
- **A text with half a surrogate pair** (`"\ud800"`) is refused by the origin and passed on here. What an operation needs to read must still be text.
- **Depth.** The origin stops at 128 nested arrays; here there is no such limit, since nothing calls itself for each level.
- **An operation with a member twice** is refused, as in the origin, but for members that RFC 6902 does not name.

## What was left out

`merge` (RFC 7396), `patch_unsafe`, and the types for building a patch in a program: a patch is its text.

**What the proof refuses.** Of 40 programs made by one wrong edit each, drawn at random (`tools/mutants`), the proof refuses 33. Of the 7 left the stored cases find 4, all in functions named above as without an `ensures`; 3 give the same answers.

## Tests

`tests/reference.txt` holds what the origin answers to 530 patches, half of which apply (`tests/reference/cases.py --store`). The documents have escaped names, members of one name, blanks and numbers in several forms; the pointers are made from the document, a part of them off by one token.

Beyond these:

- 30,000 patches drawn the same way: no answer differed, compared as values.
- 1,500 patches that each side made between two documents, applied by the other: each leads to the second document. Those of the port have 85,124 bytes together, those of the origin 85,588.
- The suite of the RFC (`json-patch-test-suite` 1.1.0, 95 cases): both answer 94 as it says. The other, which the suite turns off, has a member `op` twice, and the reader of JSON that asked kept only one of them; on that the two agree.

## Speed

Five times with a document of 704 kB, least of three runs, both asked through the same form of questions, in seconds: with no operation 0.15 (origin) and 0.07 (this package), with 5 operations `replace` 0.18 and 0.24, with 20 operations 0.22 and 0.71. Each operation that changes the document reads it again, so a long patch of a large document is slower here. A `test` does not read it again.
