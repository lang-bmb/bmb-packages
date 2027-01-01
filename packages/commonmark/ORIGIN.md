# Origin of the `commonmark` package

## Source

- The specification [CommonMark 0.31.2](https://spec.commonmark.org/0.31.2/), with the strategy of its appendix: first the blocks, line by line, then the text inside each.
- commonmark.js 0.31.2 (<https://github.com/commonmark/commonmark.js>), the reference implementation, read as published on npm: `lib/blocks.js`, `lib/inlines.js`, `lib/common.js`, `lib/render/html.js`. The port follows its steps. Its licence is BSD-2-Clause, kept unchanged in [`LICENSE-BSD-origin`](LICENSE-BSD-origin).
- The Rust crate `pulldown-cmark` 0.13.6, which this package stands in for, and the Rust crate `comrak` 1.5.0 are asked for their answers; no code is from them.
- `src/commonmark_fold.bmb` is the full case folding of Unicode 18.0 ([`CaseFolding.txt`](https://www.unicode.org/Public/18.0.0/ucd/CaseFolding.txt)), written by [`rust2bmb --tables`](../../tools/rust2bmb) by way of `tests/reference/table.py`.
- The port itself is under the repository's MIT licence.

## What it does

| Origin | Here |
| --- | --- |
| `new HtmlRenderer().render(new Parser().parse(t))`, `pulldown_cmark::html::push_html(&mut o, Parser::new(t))` | `commonmark::html(t)` |
| `new HtmlRenderer({ safe: true })..` | `commonmark::safe_html(t)` |
| `comrak::markdown_to_html(t, &o)` with the extensions `table`, `strikethrough`, `tasklist` | `commonmark::page(t, &commonmark::Options { safe, tables, strikes, tasks })` |
| the tree of a text | `commonmark_blocks::parse(t)`, whose blocks stand each before those in it, and `commonmark_inlines::parse(d, t)`, the text of one block as one row of pieces |

| Unit | What |
| --- | --- |
| `commonmark` | the HTML |
| `commonmark_blocks` | quotes, lists, headings, code, HTML, paragraphs |
| `commonmark_lines` | what a line begins with, tabs included |
| `commonmark_inlines` | emphasis, links, images, code, ends of lines |
| `commonmark_links` | labels, destinations, titles, definitions |
| `commonmark_tags` | HTML and addresses between `<` and `>` |
| `commonmark_safe` | what a page of a text that is not trusted may hold |
| `commonmark_fold` | letters without their case |

There is no tree that is rewritten. Blocks are a row in the order of the text, each with the number of the one it stands in. Emphasis does not move pieces either: a run of `*` keeps how many of its signs are left and what begins and ends at it.

The tables, strikes and tasks are those of [GitHub's specification](https://github.github.com/gfm/) 0.29. `html` and `safe_html` are `page` without them.

Left out: addresses that stand bare in the text, footnotes and the other extensions of `pulldown-cmark` and `comrak`, the places of the source, and quotes and dashes of print (`smart`).

Where the references differ from the specification or each other:

- A space that is not ASCII (U+00A0) at the edge of a paragraph stays, as the specification has it; commonmark.js takes it away.
- In the text of an image an end of a line is a space and HTML is text, as in the reference implementation in C; commonmark.js writes both as they are.
- A paragraph that is definitions alone and a line of `-` behind it leave no empty paragraph, as commonmark.js does.
- A number of a character means that character, also from 128 to 159, where commonmark.js reads Windows-1252.
- Inside a destination `(` stand in each other at most 32 deep, as in the implementation in C, so that no text takes time that grows with the square of its length.
- `safe_html` writes an empty address for one that runs a program, as the implementation in C does; commonmark.js leaves out the attribute.

With the extensions:

- The box of a task stands at the start of its item, before the paragraph when the item has one, as `comrak` writes it.
- White space behind the box is one space. `comrak` keeps an end of a line there.
- A paragraph is asked once whether its last line is the head of a table, as in the implementation in C, so that no text takes time that grows with the square of its length.
- `<strong>` in `<strong>` is written as often as it stands there. GitHub's program writes it once.

## Contracts

- **`safe_html(t)`**, and `page(t, z)` when `z.safe`: whatever t is, the page is `commonmark_safe::is_clean`. Each `<` in it begins one of the tags that this package writes. A link has `href` and perhaps `title`, a picture `src`, `alt` and perhaps `title`, code the class of its language, a list its first number, a box of a task that it is one and whether it is ticked, a cell of a table its side, and no tag has any other attribute. Every value ends at its own quote. No address begins with `javascript:`, `vbscript:` or `file:`, or with `data:` unless it is a picture, in letters of either case. So a page made this way from the text of a stranger brings no script.

  The proof is of a check, not of the writing: `commonmark_safe::clean` is proved to say yes only to such pages, and `page` gives an empty page where it says no. That has not been seen; `tests/reference/compare.py` counts it.
- Every function is proved to end, and never to read outside of a text or a row, for every input.

Without a contract, beyond that they end and stay inside, are the functions that say what the specification means, for which only the examples and the references stand: in `commonmark` `begin`, `blocks`, `code`, `finish`, `fresh`, `html`, `image`, `inside`, `is_image`, `is_tight`, `leave`, `lines`, `link`, `mark`, `opened`, `paragraph`, `part`, `program`, `raw`, `row`, `run`, `stretch`, `table`, `text`, `titled`; in `commonmark_blocks` `before`, `code`, `is_kind`, `piece`, `rest`, `sum`, `tip`; in `commonmark_inlines` `before`, `category`, `is_sign`, `is_space`, `is_special`, `is_text`, `parse`, `piece`, `spaced`, `words`; in `commonmark_lines` `closes`, `columns`, `is_blank`, `is_break`, `is_gap`, `width`; in `commonmark_links` `address`, `folded`, `is_hex`, `is_sign`, `link`, `plain`; in `commonmark_tags` `ends`, `is_alnum`, `is_letter`, `is_mail`, `is_one_of`, `is_same`, `is_space`, `small`.

**What the proof costs.** 163 definitions, 2,487 obligations, rlimit 22,176,942 (the largest query 547,739), all proved.

**What the proof refuses.** Of 20 programs made by one wrong edit each, the proof refuses 20 in `commonmark_safe`, which carries the contract above, and 7 in `commonmark_links`, where most steps have none; there the cases find 9 more, and 4 give the same answers. In `commonmark_inlines` the proof refuses 13, the cases find 6 more, and 1 gives the same answers; in `commonmark_lines` 11 and 9.

## Speed

The text of the specification 40 times (8 MB) to HTML, one machine, user seconds: 0.18 here, 0.17 with `comrak`, 0.08 with `pulldown-cmark`. Texts that are known to take some programs very long (20,000 `[`, `*a `, `<!--`, `[a](`, rows of `*`) take at most hundredths of a second.

## Tests

`gotgan test` asks for the 652 examples of the specification and for 600 texts that are not trusted.

`tests/reference/compare.py` puts texts together from signs and from parts of the examples, and asks others the same. Of 25,000, commonmark.js gives another answer for 44, `comrak` for 101 and `pulldown-cmark` for 4,389; where commonmark.js and `comrak` agree, none differs here. The text of the specification itself gives the same page with all but `pulldown-cmark`.

`tests/github.txt` holds the 12 examples of GitHub's specification for the three extensions and 300 drawn texts. `tests/reference/github.py` asks `comrak` the same for more: 26 of 20,000 differ beside the white space behind a box. Those seen have, nearly all, a line `<b>` alone behind the paragraph of an item, which goes on with the paragraph here and in commonmark.js. The package [`markdown`](../markdown) compares whole files.
