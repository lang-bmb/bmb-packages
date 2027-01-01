# Origin of the `linkcheck` package

## Source

- There is no source that was ported. Programs of the kind are `lychee` and `markdown-link-check`; this one looks only at the disk. It stands on [`commonmark`](../commonmark), which writes the HTML of a text, and [`github_slugger`](../github_slugger), which names its headings. The package is under the repository's MIT licence.

## What it does

`linkcheck [NAME..]` reads the Markdown files `NAME`, or those below the directory `NAME` (without one, `.`), and writes a line for each link that leads to no file, or behind a `#` to no heading of a Markdown file. Its last line says how many files and links it saw. It ends with 0 when none is lost, with 1 when one is, and with 2 when something can not be read.

- A link is what has `href` or `src` in the HTML of the text: links and pictures of Markdown, and tags of HTML. So what stands in code or in a comment is none.
- The places of a file are its headings, named as GitHub names them, and each `id` and `name` of a tag.
- A link that begins with `/` leads from the directory where the program runs.
- Passed over are links to other places than the disk, files and directories whose name begins with a `.`, and what the `.gitignore` in the directory that is given leaves out. Others below it are not read.
- The text and the tag that a link stands in are not shown, only the address.

## Contracts

- **`linkcheck_page::end`**, `after`, `quote`, `value` say that what they find lies inside of the page, **`linkcheck_path::directory`** and `first` what the byte there is. Every function is proved to end and never to read outside of a text, whatever the files hold.

- Without a contract that says more than that they end and stay inside are `below`, `check`, `follow`, `has`, `is_at`, `is_heading`, `is_outside`, `is_text`, `is_there`, `link`, `lost`, `mark`, `name`, `place`, `plain`, `read`, `scan`, `take`, `target`, `text` and `walk`: which link is lost is a thing to compare.

**What the proof costs.** 29 definitions, 162 obligations, rlimit 610,162 (the largest query 29,313), all proved.

## Tests

`gotgan test` gives texts and links to the units beside `main`.

`tests/reference/files.py LINKCHECK COMMONMARK_REFERENCE SLUGGER_REFERENCE DIRECTORY` runs the program in a directory and does the same with other means: the HTML and the names of the headings are from `comrak`, the HTML is read by Python. In 1,665 READMEs and other texts with 1,988 links both find the same 757 that lead nowhere, most of them in crates that are published without the files they speak of.
