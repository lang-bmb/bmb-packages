# Origin of the `aho_corasick` package

## Source

- Crate: `aho-corasick` 1.1.5 (crates.io), "Fast multiple substring searching."
- Repository: <https://github.com/BurntSushi/aho-corasick>, commit `5178060ce73d91938f8582d0360e3be031380440` (from the crate's `.cargo_vcs_info.json`).
- Files read: `src/ahocorasick.rs`, `src/automaton.rs`, `src/dfa.rs`, `src/nfa/noncontiguous.rs`, `src/tests.rs`.
- Licence of the origin: Unlicense OR MIT, taken here under MIT. The text is kept unchanged in [`LICENSE-MIT-origin`](LICENSE-MIT-origin). The port itself is under the repository's MIT licence.

## What was ported

| Origin (Rust) | Port (BMB) |
| --- | --- |
| `AhoCorasick::new`, `AhoCorasickBuilder::match_kind` | `new` in `src/aho_corasick_build.bmb`, which takes the texts and the kind |
| `MatchKind::Standard`, `LeftmostFirst`, `LeftmostLongest` | `Kind::Standard`, `First`, `Longest` in `src/aho_corasick.bmb` |
| `AhoCorasick::find`, and with an `Input` that has a span | `find_at`, from a place on |
| `find_iter` | `Walk`, made by `walk` and asked by `next`, in `src/aho_corasick_walk.bmb` |
| `replace_all_bytes` | `replace_all` |
| `BuildError` | `None` from `new` |

## Contracts

- `found`, of `find_at`: what is given is one of the texts and stands there, and it comes first by the rule of the kind among all that stand from the place on; `None` only where none of them stands. The rule is `first`: for `Standard` what ends first, of these the longest, of these the lowest number; for `First` what begins first, of these the lowest number; for `Longest` what begins first, of these the longest, of these the lowest number.
- `ready`, of `new`: the table is right for the texts given, in their order. `find_at` asks for it. So nothing that is found depends on how the table was made.
- `follows`, of `next`: the first match from where the last one ended; an empty one there is passed over.
- What is searched has less than 2^32 bytes, a text has at most 2^30, and the table at most 2^30 places; `new` gives `None` for more.

`replace_all` and the `copy` it writes with have no contract on what they write: it is what `next` finds, written one after the other, and is compared with the origin in the tests.

The contracts say what is found. They do not say how long it takes; that is measured below.

## How it is done

The origin first makes a tree of the texts, then the links from each node to its longest shorter end, then, when asked, a table of every node and letter. Here the table is made at once, one length after the other. All nodes of `l` letters first take the row of their longest shorter end, which is finished, being shorter; then each text longer than `l` goes on by one letter, to a node that is there or to a new one, and what the row had for the letter before is the new node's longest shorter end.

The origin makes another table for the two leftmost kinds, one with an end after which nothing better can come. Here one table serves the three kinds. The search stops when what it has found begins before all that is still standing in part.

As in the origin, letters that no text has share a column, a step between two nodes reads one place of one table, and when the texts begin with three letters or fewer, the next of these is looked for with `memchr` while nothing stands in part. That stops when the letters turn out to stand close together.

**Proof cost** (the compiler of 2027-01-01, Z3 4.15.4): 136 definitions, 1,692 obligations, total rlimit 45,844,396, the largest single query 504,233.

**What the proof refuses.** Of 60 programs, drawn at random from the 401 that one wrong edit makes, the proof refuses 52. One that it accepts makes `new` always answer `None`, which its contract allows, and the tests refuse it. The other 7 change no answer.

## Where it differs

With an empty text among others and a leftmost kind, the origin passes over some places where the empty text stands:

| Kind, texts, searched | origin | this package |
| --- | --- | --- |
| `LeftmostLongest`; the empty text, `ab`; `caaba` | `0..0`, `2..4`, `5..5` | `0..0`, `1..1`, `2..4`, `5..5` |
| `LeftmostFirst`; `bccaab`, `bc`, the empty text; `bbc` | `1..3` | `0..0`, `1..3` |

By the origin's own description the leftmost match is the one that begins first, and the empty text begins at 0 in `bbc`. The package does what the description says. Without an empty text, and with one under `Standard`, no difference was seen.

## What was left out

Matches that overlap (`find_overlapping_iter`), searches that must begin at the place given (`Anchored`), letters of ASCII in either case (`ascii_case_insensitive`), reading from a stream, the choice among three forms of the table (`AhoCorasickKind`), and `packed`, the search for a few texts with vector instructions.

## Speed

A text of 2.4 MB of log lines, source and prose searched for every match under `LeftmostFirst`; milliseconds a search, best of three runs. The origin is asked for its table of every node and letter (`DFA`), and uses AVX2 for its look ahead; what is built here uses what every x86-64 processor has.

| Texts | origin | origin without looking ahead | this package |
| --- | ---: | ---: | ---: |
| `USER`, `get` (not there) | 0.16 | 4.6 | 0.24 |
| `error`, `warn`, `index` (68,808 matches) | 3.9 | 6.4 | 9.2 |
| `Sherlock`, `Moriarty`, `Watson`, `Irene` (not there) | 0.34 | 4.6 | 4.6 |
| 20 words (206,642 matches) | 10.0 | 10.0 | 8.1 |
| `e`, `a` (207,191 matches) | 6.2 | 10.0 | 8.0 |

With more than three first letters the origin looks ahead with vector instructions for four to sixty-four texts at once (`packed`); the package then goes through its table, letter by letter.

## Tests

`gotgan test` builds `tests/driver.bmb` with the package and runs 1,238 cases: those of the origin's `src/tests.rs` for searches that do not overlap, under the three kinds, but for the few that hold a byte 0, and 1,000 drawn at random, each answered by the origin. They are written by `tests/reference/cases.py` with the program in `tests/reference/`, a Cargo project that is not part of the package.

100,000 cases drawn at random by the same program, without an empty text for the two leftmost kinds, were answered as the origin answers.
