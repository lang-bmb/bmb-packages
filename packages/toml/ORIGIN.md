# Origin of the `toml` package

## Source

- Crate: `toml` 1.2.3+spec-1.1.0 (crates.io), TOML for Rust.
- Repository: <https://github.com/toml-rs/toml>, commit `23bd8f1290ba88362568a322c21725986a67d37e`, `crates/toml` (from the crate's `.cargo_vcs_info.json`).
- Files read: `src/de/parser/mod.rs` and `key.rs`, and the public interface of `Table` and `Value`. The rules were written from the text of TOML 1.1 and its grammar, not from the code.
- Licence of the origin: MIT or Apache-2.0; the MIT text is kept unchanged in [`LICENSE-MIT-origin`](LICENSE-MIT-origin). `tests/official.txt` holds texts of toml-test, whose licence is [`LICENSE-MIT-toml-test`](LICENSE-MIT-toml-test). The port itself is under the repository's MIT licence.

## What was ported

| Origin (Rust) | Port (BMB) |
| --- | --- |
| `str::parse::<toml::Table>` | `toml::parse`: a `Doc` |
| `Table::get`, `Value::get` | `Doc::get`: an entry by its name in another |
| `Value` | `toml_view::value`: what an entry is, with the string, the integer or the truth value read |
| `Table::iter`, `Value::as_array` | `toml_view::links`: the entries of every table and array one after another |
| `Value::as_str` | `toml_text::string` |
| `Value::as_integer` | `toml_scan::integer` |

`toml_scan` has the words (keys, strings, numbers, dates), `toml_tape` the grammar and the nodes, `toml_names` the tables and their names, `toml_view` what a program reads from them.

## Contracts

- **The reader is the grammar** (`toml_tape::tape`, `lined`): a text is read exactly when it is lines of TOML, each a head or a pair, with at most 80 arrays and tables in braces one in another. `lined` and what it names are the grammar as definitions: `value_to`, `key_to`, `number_to`, `moment_to`, `basic_to`, `lines_to` and the others say where each thing ends, a date that the month does not have is none, and the function beside each is proved equal to it.
- **Nothing is left out** (`lines`, `held`, `run`): the nodes are the lines in the order of the text, and the nodes in an array or a table are what stands in it, one after another, with its kind and its first and last byte.
- **Why a text is not read** (`parsed`): `Fault::Grammar` is said only of a text that is not lines of TOML, `Fault::Name` only of one that is.
- **A name stands once** (`once`): no two entries of one table have the same name, and `get` gives the entry with the name or says that there is none (`found`).
- **A name is found without looking at every entry** (`toml_index`): each entry is in the list of the slot that the hash of its name and table gives, and a search that ends without one is proved to have missed none (`indexed`, `elsewhere`). The hash is the package `siphash`, with keys made from the whole text, so a text whose names all meet in one slot cannot be written down in advance. The time to read grows with the size of the text: a lock file of 20,000 packages (3.2 MB) took 6.6 s as JSON in edition 0.2.0 and takes 0.06 s.
- **When a table may be opened again** (`went_through`, `went_table`, `went_array`, `went_leaf`): what each part of a key comes to, from what has its name already: a new table or value, the one that is there, the last of an array of tables, or nothing.
- `string` gives the bytes that the text says, an escape as the UTF-8 of its character (`says`); `integer` gives the number that the digits write, and none only when something else stands there or it does not fit (`is_whole`).
- **Walking a table** (`linked`, `nearest`): `first[i]` and then `after` of each are all the entries in entry `i`, in the order of the text, and none is passed over. `value` says what an entry is (`told`), and always does: of a text and what was read from it (`of`) every node is a value, a table or an array that the text holds (`sure`), every entry of a value has such a node (`placed`), and every string is read to its last quote (`string_lands`).

Every function has a contract with an `ensures`. Not proved, and left to the tests: that the parts of a key are taken in their order from the right table, so that each pair and each head has its entry under the table that its key names, and that a text refused with `Fault::Name` is one that TOML refuses.

**Proof cost** (the compiler of 2027-01-01, Z3 4.15.4): 125 definitions, 1,596 obligations, total rlimit 38,982,751, the largest single query 502,187.

**What the proof refuses.** 480 programs, drawn at random from the 1,456 that one wrong edit makes of the functions (a comparison or a condition changed, a number, an index or an operator changed). The proof refuses 462. Five of the others are the same program. Thirteen are not: they are in the four functions that take a key through its parts and the nodes one after another (`walk`, `fill`, `leave`, and what `parse` does with their answer), whose contracts do not say which table a key comes to; the tests refuse them all. Built without the proof and run on the cases, 280 give other answers, 138 stop with a trap or for lack of room, and 62 answer as before. That was edition 0.1.0. In 0.2.0 all 138 such programs of the eight functions from `parse` to `value` were tried: the proof refuses 101, among them all of `toml_view`, 10 are the same program, and 27 give other answers, in those four functions and `enter`, for the same reason. In 0.3.0 all 63 of the six functions of the index and of `parse`: the proof refuses 51, 11 are the same program, and one is the known one of `parse` and `fill`. One of the 11 gives the index too few slots: that is slower and nothing else, and no contract speaks of time.

## Differences from the origin

- A dotted key does not reach into an array of tables. The origin refuses `b.y = 2` in `[a]` after `[[a.b]]`, as the official tests ask, and takes `b.y.z = 2`, which it adds to the last table of the array.
- No line may end between the key of a pair, its `=` and its value, as the grammar of TOML 1.1 says. The origin takes that in a table in braces.
- An integer that does not fit 64 bits is read, and `integer` says none. The origin refuses the text.
- A number with a fraction or an exponent, and a date, are given as the bytes that stand there.
- A key may have any number of parts. The origin takes up to 79.

There is no other difference: of 105,000 texts drawn at random, made of heads and pairs or of the official texts with a few bytes changed, the answer is the same but for those above. All 712 texts that toml-test has for TOML 1.1 get the answer that it asks for.

## What was left out

Writing TOML, values with fractions as numbers, the places and words of the origin's messages, reading into a struct (`serde`), and the order in which `Table` gives its names (the entries are in the order of the text).

## Tests

`gotgan test` builds `tests/driver.bmb` with the package and runs 834 cases: 88 written by hand, the 646 official ones of up to 160 bytes, and 100 drawn at random, whose expected output was computed by the origin (`tests/reference`, a Cargo project that is not part of the package).
