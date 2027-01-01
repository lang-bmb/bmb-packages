# Origin of the `github_slugger` package

## Source

- The Rust crate `comrak` 1.5.0 (<https://github.com/kivikakk/comrak>), `src/html/anchorizer.rs`, whose `Anchorizer` follows what GitHub does; the npm package `github-slugger` is for the same. The port follows its steps. Its licence is kept unchanged in [`LICENSE-BSD-origin`](LICENSE-BSD-origin).
- `src/github_slugger_lower.bmb` is the table of small letters of Unicode 16.0 ([`UnicodeData.txt`](https://www.unicode.org/Public/16.0.0/ucd/UnicodeData.txt)), written by [`rust2bmb --tables`](../../tools/rust2bmb) by way of `tests/reference/table.py`.
- The port itself is under the repository's MIT licence.

## What it does

| Origin | Here |
| --- | --- |
| `Anchorizer::new()` | `github_slugger::new()` |
| `a.anchorize(t)` | `github_slugger::slug(&mut a, t)` |
| | `github_slugger::plain(t)`, the anchor before it is looked at whether another has it |

A heading becomes small letters, each space a `-`, and of other signs only `-`, `_` and the like stay. The heading is the text that is seen: signs of Markdown are taken off before.

The capital sigma at the end of a word becomes `ς`, as in Rust. What ends a word is told by the categories of `unicode_category` and four signs.

## Contracts

- **`slug`**: the anchor was not given before by this `Slugger`, and is now; those that were given still are. So two headings of a text never have one anchor, whatever they say, also when a heading says `Foo 1` behind two that say `Foo`. An empty answer, which promises nothing, comes only after 4,294,967,296 headings that say the same.
- **`take`**: what was there stands at its place or the next.
- Without a contract that says more than that they end and stay inside are `free`, `is_last`, `kind`, `letters`, `new`, `numbered`, `plain`, `rank` and `stays`: what an anchor looks like is a thing to compare.

**What the proof costs.** 14 definitions, 61 obligations, rlimit 7,242,113 (the largest query 543,359), all proved.

## Tests

`gotgan test` asks for the anchors of 402 texts. `tests/reference/compare.py` puts headings together from words and signs and asks `comrak` the same, then for each of the 40,000 characters that Unicode 16.0 names, alone and in a word: of 110,156 texts none differs.
