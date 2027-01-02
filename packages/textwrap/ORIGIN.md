# Origin of the `textwrap` package

## Source

- Crate: `textwrap` 0.16.2 (Rust), "Library for word wrapping, indenting, and dedenting strings".
- Repository: <https://github.com/mgeisler/textwrap>, read as published on crates.io.
- Files read: `src/core.rs`, `src/wrap.rs`, `src/wrap_algorithms.rs`, `src/wrap_algorithms/optimal_fit.rs`, `src/word_separators.rs`, `src/word_splitters.rs`, `src/fill.rs`.
- Licence of the origin: MIT, kept unchanged in [`LICENSE-MIT-origin`](LICENSE-MIT-origin). The port itself is under the repository's MIT licence.

## What was ported

| Origin (Rust) | Port (BMB) |
| --- | --- |
| `fill`, `wrap`, `Options` | `textwrap::fill`, `Options` |
| `WordSeparator::AsciiSpace`, `WordSplitter::HyphenSplitter`, `break_words`, `display_width` | `textwrap_words::words`, `at_hyphens`, `broken`, `display_width` |
| `wrap_first_fit` | `textwrap_fit::first_fit` |
| `wrap_optimal_fit` | `textwrap_even::even_fit` |

Left out: the separator of Unicode's line breaking rules (the origin's default), hyphenation by dictionary, `\r\n`, `refill`, `indent`, `dedent`, columns, and other penalties than the default ones.

## Contracts

- **Nothing but spaces is left out.** The words, and the pieces after each step (`at_hyphens`, `broken`, `led`), stand one after another from the first byte of a line of text to its last, with spaces only between them (`are_words`); each is measured by `display_width`. `write_lines` writes for each line its indent and the bytes from its first word to its last, as they are, and nothing else (`are_written`).
- **`first_fit`** makes lines that fit, or that hold one word; the next word would not have fitted (`is_full`). `needs_fewest` proves from it that no other way of breaking the same words into lines that fit has fewer lines.
- **`even_fit`** finds a way that costs as little as `least` says, and `none_cheaper` proves that no way costs less. A line costs 1000, and the square of the columns it leaves, or 2500 for each column it has too many; the last line costs nothing for what it leaves, but 25 when it is one word shorter than a quarter of a line. Those are the origin's penalties.
- **`fill`** puts these together for each line of a text. It has no contract of its own: the pieces and the ends of the lines are not in its answer.

Where a word may be cut is not in the contracts: that `at_hyphens` cuts only after a hyphen between two letters or digits, and that `broken` cuts only what is too wide, is compared. `textwrap_words::is_alnum` has no contract: it says what `unicode_segmentation::is_word` says of one letter.

**Proof cost** (the compiler of 2027-01-02, Z3 4.15.4): 47 definitions, 785 obligations, total rlimit 16,208,749, the largest single query 663,655.

**What the proof refuses.** Of 40 programs made by one wrong edit each (`tools/mutants`) the proof refuses 31, and the stored cases find the other 9. Five of those gave the same answers at first: the texts had no hyphen beside the first and last of the letters and digits, no indent of one column, and no byte 127 in an escape sequence. Now they have.

## What was changed, and why

- **Whole numbers in place of `f64`.** The origin adds widths and costs as `f64` and returns an error when a cost is infinite. Here they are `usize`. Past 1,048,576 words or columns in one line of text, or a word of more than 2^30 columns, the lines are filled in order instead.
- **The least cost is found by trying each start of the last line, from the nearest back**, until what is too wide costs more than the best so far. The origin uses the SMAWK algorithm, which needs a cost of a certain shape; the penalties for a short last line, and a first line of another width, do not have it. Of ways that cost the same, the one whose last line starts sooner is taken, as in the origin. No answer differed in the comparison.
- **The later lines of a text.** In the origin the first line after each line feed has the width of the *first* line of the text, but the indent of the others: with a longer indent for the others it is wider than asked (`10` columns, six spaces before each line but the first, `a`, line feed, `bbb ccc`: the last line has 13). Here it has the width of the others.
- **An empty line stays empty.** The origin gives it an indent when words may be broken and the first indent is not empty, and none otherwise.
- **The text is any row of bytes.** Where no character of UTF-8 stands, a byte sequence has one column.

## Speed

7 MB of English text in lines of 200 words, broken at 80 columns, one machine, user seconds, here and with the origin: 0.33 and 0.16 for lines filled in order, 0.52 and 0.44 for even ones.

## Tests

`gotgan test` asks for 700 texts (`tests/cases.txt`, with the origin's answers), and for four where the package differs on purpose. `tests/reference/random_.py` writes such texts for `tests/driver.bmb` and for the origin (`tests/reference`): words of letters, hyphens beside the ends of each run of letters, wide and joined characters and escape sequences of terminals, widths from 0 to 80, and indents. Of 120,000 texts, half of them with even lines, no answer differs.
