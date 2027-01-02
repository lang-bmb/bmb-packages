# Origin of the `doctext` package

Nothing was ported. The program stands on `zip`, which reads the archive that a `.docx` or an `.odt` file is, and on `quick_xml`, which reads the XML in it. What the tags mean is from ECMA-376 (WordprocessingML) and from OpenDocument 1.3.

## The program

`doctext FILE` prints the text of the document: `word/document.xml` or `content.xml` of the archive, whichever stands first.

- A paragraph or a heading is a line. So is a paragraph in a cell of a table.
- A tab and a line break are what they are. `text:s` is its number of spaces, at most 9,999.
- A reference is its character. An entity that the document declares itself is not looked up and stands as it is written.
- Not printed: the settings of paragraphs, deleted text, comments, headers and footers, the footnotes of a `.docx` file (they are in another entry), and the second writing of a drawing for old programs (`mc:Fallback`), which would give its text twice.
- The tags are known by the prefixes that the programs write (`w:`, `text:`), not by their namespaces.
- It ends with 0, or with 2 and a message when the file can not be read.

## Contracts

- **`doctext_text::text`** gives, with the text, the place where each event of the XML begins in it (`told`). Every piece of text and every CDATA section that stands between the tags of a paragraph's text, and not between tags that hide (`shown`), stands in the output at its place byte for byte, and ends before the next begins: no text is left out, changed or moved.
- `add`, `copy`, `is_hider`, `is_holder`, `named`, `put`, `refer` and `stepped` are the steps to it. `opened` and `refer` are proved only to leave alone what is there; which white space a tag gives, and the bytes of a reference's character, are to be read there.
- Without a contract are `end`, `form`, `is_paragraph`, `main` and `show`; `spaces` only says its limit.

**What the proof costs.** 21 definitions, 300 obligations, rlimit 1,905,198 (the largest query 100,499), all proved.

**Wrong versions.** Of the 200 one-place changes `bmb mutate` makes of `doctext_text`, 30 were drawn: the proof refuses 13 and the cases find 16 more. One gives the same answers: `text:s` at the very end of a tag, where nothing can stand behind it.

## Tests

- `tests/cases.txt`: 82 small documents, drawn from the tags of both formats, and what Python's `expat` reads from each.
- `tests/reference/text.py DOCTEXT FILE..` compares the program with Python on files. 466 files are read alike: 160 Markdown texts of this project written as `.docx` and `.odt` by pandoc, the 78 OpenDocument files that come with LibreOffice, and 68 `.docx` files that LibreOffice wrote.
