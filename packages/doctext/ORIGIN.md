# Origin of the `doctext` package

Nothing was ported. The program stands on `zip`, which reads the archive that a `.docx` or an `.odt` file is, and on `document_text`, which reads the text of the XML in it. What the tags mean is from ECMA-376 (WordprocessingML) and from OpenDocument 1.3.

## The program

`doctext FILE` prints the text of the document: `word/document.xml` or `content.xml` of the archive, whichever stands first.

- A paragraph or a heading is a line. So is a paragraph in a cell of a table.
- A tab and a line break are what they are. `text:s` is its number of spaces, at most 9,999.
- A reference is its character. An entity that the document declares itself is not looked up and stands as it is written.
- Not printed: the settings of paragraphs, deleted text, comments, headers and footers, the footnotes of a `.docx` file (they are in another entry), and the second writing of a drawing for old programs (`mc:Fallback`), which would give its text twice.
- The tags are known by the prefixes that the programs write (`w:`, `text:`), not by their namespaces.
- It ends with 0, or with 2 and a message when the file can not be read.

## Contracts and tests

What is proved of the text, and the tests, are in `document_text`. The program finds the entry and prints. Without a contract are `end`, `form`, `main` and `show`, which speak to the system or name the two entries.
