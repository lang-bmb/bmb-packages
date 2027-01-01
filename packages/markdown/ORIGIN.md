# Origin of the `markdown` package

## Source

- There is no source that was ported. It is the program to the package [`commonmark`](../commonmark), as `comrak` and `cmark-gfm` are to theirs, and takes the options of none of them: a text is not trusted unless the command line says `--unsafe`. The package is under the repository's MIT licence.

## What it does

`markdown [--unsafe] [-p | --plain] [FILE]` writes the HTML of the Markdown text in the file, or of standard input, with the tables, ~~strikes~~ and tasks that GitHub adds to CommonMark; with `--plain` without them. It ends with 0, and with 2 when the command line or the file can not be read. The mark of the order of bytes at the start of a file is left out, and bytes that are not UTF-8 are read as U+FFFD.

It writes what stands between `<body>` and `</body>`, no whole page.

## Contracts

- **`markdown_page::page`**: unless `--unsafe` was given, the page is `commonmark_safe::is_clean`, whatever bytes the file holds: no tag, attribute or address but those that `commonmark` names there. That `main` writes this page and no other is two lines to read.

The functions `long`, `read` and `short` of `markdown_args`, and `input`, `main` and `tell` of `main`, have no contract that says more than that they end and stay inside.

**What the proof costs.** 7 definitions, 7 obligations, rlimit 11,173 (the largest query 3,916), and those of the packages it stands on, all proved.

## Tests

`gotgan test` gives the arguments and the text to the units beside `main`.

`tests/reference/files.py MARKDOWN REFERENCE DIRECTORY` runs the program on each `.md` file below a directory and asks `comrak` (the program in `packages/commonmark/tests/reference`) for the same with its three extensions.
