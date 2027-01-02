# Origin of the `xlsx` package

Nothing was ported. What the tags mean is from ECMA-376 (SpreadsheetML). It stands on [`quick_xml`](../quick_xml), which reads the XML, and on [`csv`](../csv), whose table it fills. It also writes a table as a sheet. The programs are [`xlsx2csv`](../xlsx2csv) and [`csv2xlsx`](../csv2xlsx).

## What it reads

- `xlsx_book`: the sheets of a book with their names, and the files of the archive that its relations lead to.
- `xlsx_sheet`: the texts that the cells of a book share, and the cells of a sheet that hold a value.
- `xlsx_grid`: the row and the column that a name such as `BC12` says, and the table in which the cells stand.

Tags and attributes are known by their names without the prefix, not by their namespaces.

- The table begins at A1 and goes to the last row and the last column in which a cell has a value. So every row has the same number of fields, and a cell with only a format does not count.
- A cell is what the file writes as its value. A number is not rounded and not formatted: **a date is the number of its day**. The value of a formula is the one that the program which wrote the file worked out. A cell of a truth value is `TRUE` or `FALSE`, and an error is its name, as in `#N/A`.
- Of a text, what says how it is read aloud (`rPh`) is left out. An end of a line in the XML is one line feed, as XML wants it. `_x000D_` and the like stay as they are written.
- A cell with no name stands behind the one before it, and a row with no number below the one before it. Cells that do not go on row by row and from left to right, a name that is none, or a number of a shared text that is not there, give an error and no table.

## What it writes

`xlsx_write::sheet` gives the XML of a sheet for a table of `csv`, and `book` that of a book with one sheet.

- A field is a number when it is written as a number would be written again: at most 15 digits, with no zero before them or at the end of a fraction, and not `-0`. Every other field is text, so `007`, `1.50`, `1e5` and `=A1+1` are not changed. An empty field gives no cell.
- What a sheet does not hold gives no XML: more than 1,048,576 rows or 16,384 columns, a field of more than 32,767 characters as Excel counts them (in units of UTF-16), and bytes that are not UTF-8 or a character that XML does not have.
- **`_x000D_` and the like are written as they stand.** The format lets a program read them as the character of that number, and Excel does; `xlsx2csv` and `openpyxl` do not.

## Contracts

- **`xlsx_grid::table`** gives the table of m rows and n columns for the cells of a sheet, and `holds` says what it is: each cell's text stands byte for byte in the field of its row and its column, every other field is empty, and each row has n fields. With the contract of `csv::write`, whose text is read back as the same table, this goes from the cells to the CSV.
- `xlsx_grid::named` gives the row and the column that a name such as `BC12` says (`names`): letters count as a number of base 26 without a zero, and nothing else may stand in the name.
- `xlsx_sheet::sheet` gives cells that are in order, no two in one place, each in the limits of the format (`good`), which is what `table` asks for.
- `xlsx_write::letters` writes the name of a column, and it is the one that `xlsx_grid` reads as this column. What `quick_xml_escape::escape` writes for the text of a cell is read as that text.

**What the contracts do not say.** That the text of a cell is the one that stands in the XML: this is tested, not proved. Nor is it proved that `sheet` of `xlsx_write` writes every field in its place. Without a contract are `book`, `cell`, `fits`, `is_number`, `may_name`, `number`, `units`, `attribute`, `is`, `named` of `xlsx_sheet`, `kind`, `opens`, `strings`, `sheets`, `or_none`, `target`, `ends`, `path` and `relations`; `gather`, `value`, `share` and `copy` only say that the output does not get shorter.

**What the proof costs.** 55 definitions, 753 obligations, rlimit 8,357,854 (the largest query 599,278), all proved.

**Wrong versions.** `bmb mutate` makes 87 one-place changes of `xlsx_grid` and 318 of `xlsx_sheet`; 25 of each were drawn. The proof refuses 35 and the cases find 12 more. Three give the same answers: two limits of a loop that only ends the reading of a name earlier, and a place that nothing reads. Of the 246 changes of `xlsx_write` 40 were drawn: the proof refuses 15 and the cases find 23 more; two give the same answers, for a byte that no UTF-8 text has and for a length at which both branches do the same.

## Tests

- `tests/cases.txt`: 160 small sheets: most are drawn from the kinds of cells and of texts that the format has, a part of them wrong, and ten stand at a limit or an order that no drawn one had; and what Python gives for each.
- `tests/reference/sheet.py` is the same program with Python's own modules for ZIP, XML and CSV. On 16,000 more drawn sheets and on 1,332 sheets of 1,052 files the two print the same bytes. The files are the tests of the crates `rust_xlsxwriter` and `umya-spreadsheet` and of the Python packages `xlsx2csv` and `python-calamine`. Two more files are no archives, and both refuse them.
- On every fourth of these files the texts and numbers were also compared with what `openpyxl` reads: 3,321 cells, all the same.
- A sheet with 480,000 cells takes 0.28 s, and the Python program 7.0 s.
- `tests/write.txt`: 120 tables, 47 names of sheets and three lengths of a field, and what `tests/reference/write.py` gives for them: the XML, byte for byte, and the CSV that is read back from it. On 30,000 more drawn tables, and on those at the limits of a sheet, the two give the same.
