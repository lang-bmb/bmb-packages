# Origin of the `docx2md` package

Nothing was ported. The program stands on `zip` and `inflate`, which open the file, on `quick_xml`, which reads what is in it, and on `commonmark`, with which it reads each line that it wrote. What the tags mean is from ECMA-376 (WordprocessingML).

## The program

`docx2md FILE` prints the text of a .docx file as Markdown, with the tables and strikes of GitHub.

- Paragraphs with the styles `heading 1` to `heading 6`, `Title`, and with styles that stand on one of these or have an outline level are headings.
- Lists have `-` or their numbers, each level moved in under the text before it. Quotations, code and rules are known by the styles that `md2docx` and pandoc give them.
- Bold, slanted and struck out letters have the marks of Markdown. Where those marks would be read in another way, as in `a**.**b`, or where programs differ, as in `a**~~b~~**c`, the line has `<strong>`, `<em>` and `<del>`.
- Letters that Markdown has a meaning for stand behind a backslash, only where they would be read so.
- A table has its first row as the head, because one of GitHub has to have a head. A cell over some columns has empty ones behind it, and its paragraphs stand on one line with `<br>`.
- A picture is its description, with the name of its file in the archive as the address. The pictures are not written.
- Text that is hidden or taken out is left out. Notes, headers, footers and comments are not read.
- It ends with 0, or with 2 and a message. When a line may be read as something else, it says so on the error output and ends with 0.

## Contracts

- **A line is read as it was** (`docx2md_line::markdown`): when `sound` is true, `docx2md_heard::heard`, which reads the line with `commonmark` by the rules of CommonMark and GitHub, gives the letters that the paragraph, heading or cell has in the document, blanks left out, each with its looks (bold, slanted, struck out, code), and the same links at the same places. The function reads each line before it gives it. `docx2md_text::markdown` says whether all the lines were.
- `docx2md_line::mark`: a text is written with each byte as it is, behind a backslash where the byte is a sign that needs one; a backslash always has one.
- **Not proved**: that each line comes from the right place of the XML, and what stands around the lines: the lists, tables, headings and code. These are tested.
- **Without an `ensures` in the contract**: in `main`, `markdown`, `part` and `text`; in `docx2md_heard`, `heard`, `lead`, `letter`, `letters`, `link`, `look`, `mark`, `meant`, `nothing`, `piece`, `run`, `step`, `turn`, `uncelled` and `word`; in `docx2md_line`, `add`, `address`, `begin`, `cease`, `code`, `hex`, `is_blank`, `is_plain`, `lasts`, `lead`, `mixes`, `pick`, `repeat`, `sign`, `tidy`, `words` and `write`; in `docx2md_parts`, `attribute`, `copy`, `is`, `known`, `leads`, `level`, `lists`, `opens`, `starts` and `styles`; in `docx2md_text`, `blank`, `blanks`, `close`, `close_code`, `count`, `end`, `end_row`, `finish`, `fresh`, `hides`, `item`, `lead`, `letter`, `letters`, `markdown`, `open`, `part`, `picture`, `put`, `refer`, `says`, `set` and `text`. What those of `docx2md_heard` say is their own text: they are the reading that the contract of a line names. The others write their pieces of a line, which is read before it is given, or of what stands around it.

## Tests

- `tests/reference/cases.py` holds the program against two others. Each of the 652 examples of CommonMark 0.31.2 is written as a .docx file by `md2docx`, read by this program, and written by `md2docx` again: 615 of the files have the same paragraphs, with the same styles, lists, numbers, depths and letters. The 37 others have what a .docx file of `md2docx` does not hold as such: code, headings and quotations inside of quotations and at the start of items, HTML, links around nothing, and a list that goes on with the number of the one before it.
- 4,000 documents were drawn whose paragraphs are runs of letters that Markdown has a meaning for, bold, slanted, struck out and links as they fall. Pandoc 3 finds the same letters looking the same in the Markdown of all of them, and the program was in doubt about none.
- `tests/cases.txt`: 203 documents, of both kinds, and nine written by hand for what the others do not have: styles that stand on others, letters turned off, what is hidden or taken out, fields, cells over columns, a picture, quotations one after another. The Markdown in them is what the program gave.
- A file written by pandoc and the same one saved by LibreOffice give the same Markdown.

**Wrong versions.** Of the 1,457 one-place changes `bmb mutate` makes, 40 were drawn: the proof refuses 14 and the cases find 21 more. Of the five that are left, two showed what the cases did not have (two quotations one after another, a picture) and are seen by cases that were added; the others give the same answers on every document.
