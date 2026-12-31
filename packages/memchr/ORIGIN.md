# Origin of the `memchr` package

## Source

- Crate: `memchr` 2.8.4 (crates.io), "Provides extremely fast (uses SIMD on x86_64, aarch64 and wasm32) routines for 1, 2 or 3 byte search and single substring search."
- Repository: <https://github.com/BurntSushi/memchr>, commit `9a179612d1a534ccd33546b9b21b44cc4ab3dfa6` (from the crate's `.cargo_vcs_info.json`).
- Files read: `src/memchr.rs`, `src/memmem/mod.rs`, `src/memmem/searcher.rs`.
- Licence of the origin: Unlicense OR MIT, taken here under MIT. The text is kept unchanged in [`LICENSE-MIT-origin`](LICENSE-MIT-origin). The port itself is under the repository's MIT licence.

## What was ported

| Origin (Rust) | Port (BMB) |
| --- | --- |
| `memchr`, `memchr2`, `memchr3` | the same names in `src/memchr.bmb` |
| `memrchr`, `memrchr2`, `memrchr3` | the same names |
| `memchr_iter` and its kind, from the front and the back | `next`, `next2`, `next3`, which look from a place on, and `last`, `last2`, `last3`, which look before one |
| `memmem::find` | `find` in `src/memchr_text.bmb` |
| `memmem::Finder`, `find_iter` | `Finder`, made by `finder` and asked by `next` from a place on |

New here: `next_pair`, the first place where two bytes stand in a row, or the first of them at the very end. A reader whose bytes come in pieces asks this where a boundary can begin.

## Contracts

- `found` and `found_back`: the place given holds one of the bytes, and no place before it (behind it) does; `None` only where there is none. `first` says the same of a search from a place on.
- `find` gives what `std::bytes::found` says: the first place where the text stands, or that it stands nowhere. `next` says so from a place on, for a `Finder` that is `ready`, which `finder` makes.
- A text that is prepared has at most 2^30 bytes. `find` looks for a longer one with `std::bytes::find`.

The contracts say what is found. They do not say how long it takes; that is measured below.

## How it is done

The origin has a version of each search for each family of processors, written with their vector instructions, and chooses one when it runs. BMB has no such instructions. Here a loop counts the hits in a block of 64 or 16 bytes and has no way out in the middle, and the compiler makes vector instructions of it. When a block has a hit, the place is looked for byte by byte.

A text is looked for by two of its bytes, those that are rarest by a short table of how common bytes are in text. Where both stand, the text is compared. When comparing has cost more than 4,096 bytes beside one for each place passed, the search goes on with the table of Knuth, Morris and Pratt, which never looks back, so the time stays linear in what is searched. The origin uses the two-way algorithm for that.

## What was left out

Looking for a text from the back (`rfind`, `FinderRev`), the choice of how common bytes are (`FinderBuilder::build_forward_with_ranker`), and the searches of one family of processors (`arch`).

## Speed

A text of 1.2 MB searched for every place; microseconds a search, best of five runs. The origin runs with AVX2; what is built here uses what every x86-64 processor has.

| Looked for | origin | this package | `std::bytes::find` |
| --- | ---: | ---: | ---: |
| a byte that is not there | 17 | 35 | |
| `\n`, a line's end | 183 | 402 | |
| `e` | 911 | 2,883 | |
| two bytes that are not there | 26 | 72 | |
| `a proof that is not there` | 58 | 127 | 1,887 |
| `the maintainer` | 51 | 97 | 2,347 |
| `ion` | 316 | 677 | 1,971 |
| `Rust` | 56 | 76 | 1,142 |

In 200,000 times `a`:

| Looked for | origin | this package | `std::bytes::find` |
| --- | ---: | ---: | ---: |
| `b` and 1,000 times `a` | 2.8 | 26 | 97 |
| 500 times `a`, `b`, 500 times `a` | 425 | 2.9 | 54,230 |

## Tests

`gotgan test` builds `tests/driver.bmb` with the package and runs 60 cases of five searches each. `tests/reference.txt` holds what the origin answers (`next_pair`, which it does not have: the places by definition), written by the program in `tests/reference/`. 300,000 searches drawn at random by the same program are answered alike.

Of 581 versions of the package with one small change, all 122 that answered wrongly and all 286 that stopped or did not end were refused by the proof. 128 were accepted; each answers the same, and changes only how large a block is, when it is tried, or which bytes are taken for rare.
