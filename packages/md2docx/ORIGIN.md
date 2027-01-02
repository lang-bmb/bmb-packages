# Origin of the `md2docx` package

Nothing was ported. The program stands on `commonmark`, which reads the Markdown text, on `zip`, which writes the archive, on `png`, which says how large a picture is, and on `document_text` and `quick_xml`, with which it reads what it wrote. What the tags mean is from ECMA-376 (WordprocessingML).

## The program

`md2docx MARKDOWN DOCX` writes the text, with the tables, strikes and tasks of GitHub, as the new file DOCX.

- Headings have the styles `heading 1` to `heading 6`, so that a word processor can make a table of contents of them. Quotes, code and rules have styles of their own.
- Lists are lists of the word processor, nine levels deep; a list with numbers begins with its own number. An item that begins with something else than text has its point on a line of its own.
- A task has `☐` or `☒` before its text.
- A link leads where it does in the Markdown. One inside of the document (`#name`), and an address that runs a program (`javascript:`), is only its text.
- An image that is a PNG file beside the Markdown text stands in the document, 96 pixels an inch and no wider than the page; its description is what a word processor reads out for it. The address is seen from the folder of the text. Of any other image (on the web, of another kind, not there) the description is there, as a link to the address.
- HTML stands as it is written, in the letters of code.
- A file that is there already is not written over. It ends with 0, or with 2 and a message.

## Contracts

- **What is written is read back** (`md2docx_write::document`): `document_text::text`, which the program `doctext` prints, gives for the XML that was made the text that was put in, byte for byte. `document` reads its XML before it gives it, and gives none when another text is read; no document is known for which this happens.
- From `zip_write::archive`: the archive is read as the parts that were put in.
- **Not proved**: that the text which was put in is the one of the Markdown, and everything that is not text: styles, lists, tables and where the links lead. These are tested.
- **Without an `ensures` in the contract**: in `main`, `end`, `file`, `main` and `picture`, which speak to the system; in `md2docx_parts`, `file`, `item`, `leads`, `levels`, `lists` and `name`; in `md2docx_write`, `block`, `end`, `inside`, `is_counted`, `leave`, `less`, `letter`, `link`, `more`, `options`, `picture`, `program`, `raw`, `row`, `run`, `say`, `start`, `stretch`, `table`, `turn` and `words`. Each writes its piece of the XML; what they write together is read before it is given.

## Tests

- `tests/cases.txt`: 717 texts, the examples of CommonMark 0.31.2 and drawn texts with GitHub's tables, strikes and tasks, and the text of the HTML that belongs to each. They are the cases of `commonmark` but for those with HTML of their own. `tests/reference/cases.py` makes them.
- The same script runs the program on them, reads the files with Python, and holds them against the HTML: each paragraph with its style, list, number, depth and side, and each letter with what it is. The 717 are the same. What is not compared is the emphasis in the description of an image, which HTML does not have.
- `tests/xml.txt`: the XML of 119 of these files, and of eight texts for what HTML does not show: signs that XML does not have, deep lists and quotes, tags inside of a line, and addresses that run a program.
- `tests/pictures.txt`: the XML of a text with two pictures. Pandoc takes the pictures out of a file of the program as they were.
- LibreOffice and pandoc open what the program writes; a page with each kind of block was looked at in LibreOffice, and pandoc reads the lists, the numbers they begin with, the links and the tables of it. 150 documents of this project are written, the largest of 0.5 MB in 0.06 s.

**Wrong versions.** Of the 442 one-place changes `bmb mutate` makes of `md2docx_write`, 40 were drawn: the proof refuses 19 and the cases find 13 more. Of the eight that are left, one is seen by a case that was added for it (a tag inside of a line stands in the letters of code); the others are bounds moved by one where both sides do the same, and numbers that nothing reads.
