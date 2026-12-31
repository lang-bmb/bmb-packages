# Origin of the `shlex` package

## Source

- Crate: `shlex` 2.0.1 (crates.io), "Split a string into shell words, like Python's shlex."
- Repository: <https://github.com/comex/rust-shlex>, commit `e82b1411beb7c92871c2c078c9ab415bbcf207ef` (from the crate's `.cargo_vcs_info.json`).
- Files read: `src/bytes.rs`, `src/lib.rs`, `src/quoting_warning.md`.
- Licence of the origin: `MIT OR Apache-2.0` (its `Cargo.toml`). This port uses it under the MIT licence. The origin's notice is `Copyright (c) 2015 Nicholas Allegra (comex).` Its two licence texts are kept unchanged in [`LICENSE-MIT-origin`](LICENSE-MIT-origin) and [`LICENSE-APACHE-origin`](LICENSE-APACHE-origin). The port itself is under the repository's MIT licence.

## What was ported

| Origin (Rust, `shlex::bytes`) | Port (BMB, `src/shlex.bmb`) | Contract |
| --- | --- | --- |
| `split(in_bytes)`, the iterator `Shlex` | `split(t) -> Option<Vec<Vec<u8>>>` | exact, both ways: `split_as` |
| `Quoter::quote`, `try_quote` | `quote(s, allow) -> Result<Vec<u8>, QuoteError>` | reads back, is safe, and is refused exactly for the byte 0: `quoted_as` |
| `Quoter::join`, `try_join` | `join(ws, allow) -> Result<Vec<u8>, QuoteError>` | the same for a line of words: `joined_as` |
| `Quoter::allow_nul` | the parameter `allow` | |

The functions over `&str` are the ones over bytes on `s.as_bytes()`, as in the origin.

## Contracts

All of them are stated and proved, with no `assume`, no `#[external_body]` and no unproved termination.

- **The grammar is a function of the text alone.** `step(t, i, mode)`, `turn(t, i, mode)`, `gives` and `given` say what the byte at `i` does: how far the reader goes, inside which quotes it is then, and which bytes the word gets. `word_end`, `word_len` and `word_at` follow the steps of one word; `skip`, `start`, `count` and `all_end` follow the words of the line. None of them mentions what the code builds.
- **`split`**: `None` exactly when the text ends inside quotes or after a backslash; otherwise as many words as the line has, and each byte of each word is the one the grammar gives.
- **`quote`**:
  - it reads back: read by the same grammar, what is written is one word, `s` itself;
  - it is safe (`safe`): outside quotes only the bytes of `bare` stand; inside double quotes a backslash stands only before `"` or a backslash, and `$`, `` ` ``, `!` and `^` never do; inside single quotes `^` stands only right after the opening quote. Reading back does not give this: `split` reads `$(rm)` as itself, a shell does not;
  - `Err` exactly when `allow` is false and the word holds the byte 0.
- **`join`**: the line splits (`all_end`), into `ws` (`are_words`), with one space between two words, each of them safe.
- **`one_reading`**: two lists that both are the words of one line are the same words. With it, a caller of `join` and then `split` gets its own words back.

**Why `safe` is in the contract.** A first version said only that the word reads back. A function that writes every word without a blank, a quote or a backslash as it is, `$(rm)` among them, meets that contract, and the proof of it goes through. Counting the mutants of the package showed nothing: they change one function at a time, and the contract of the inner function `piece` refuses each of them.

What the contract of `quote` does not say is which of the safe ways to write a word is chosen (`'a b'` or `"a b"`). The choice is the origin's, is stated for one piece of a word (`piece`), and is checked by the tests.

## What was changed, and why

- **The iterator became a function** returning every word. `line_no` and the words read before an error are not given.
- **`Cow` became an owned result:** a word that needs no quotes is copied.
- **The origin's three flags** (which ways of quoting are still open) are three `bool`s here and one `u8` there.
- **The table of bytes that need no quotes** is a test of ranges here and a 128-bit mask there.
- **`split` takes texts shorter than 2^60 bytes** (`requires`): the length of a vector of vectors is bounded by it.

## What was left out

- `Shlex::line_no`, `had_error`, the deprecated free functions of the 1.x line and the C-like `Quoter` builder.

## Tests

The suite is declared in `package.json` and run by `gotgan test` (gotgan's format `ARGS|STDIN|STDOUT`).

- **`tests/cases.txt`, 49 cases**, from the origin's tests in `src/lib.rs` and `src/bytes.rs`: `test_split` (21), `test_lineno` (its words), `test_quote` (25), `test_fallible` (2).
- **`tests/reference.txt`, 2,185 cases**, with the expected values computed by the origin crate itself (`tests/reference/`, a Cargo program depending on `shlex = "=2.0.1"`): every line of up to three bytes over the eight bytes the splitter tells apart, each of the 256 bytes quoted, every pair over thirteen bytes the quoter tells apart, and pseudo-random lines, words and lists of words, each list also joined and split again.
- The build with the proofs and all 2,234 cases: every one passes.
- **Mutants:** of the 300 that `bmb mutate` makes, 283 change what the package answers on 4,681 lines, 2,955 words and 784 lists of words, and the proof refuses each of the 283.

**Proof cost** (the compiler of 2026-12-31, Z3 4.15.4): 61 definitions, total rlimit 8,908,326, the largest single query 501,046. Before its predicate for the beginning of a text gave way to `std::bytes::prefix`, `bmb stability` over seeds 0 to 4 finds no definition whose verdict depends on the seed; the largest spread is 3.31x (`over_selves`).
