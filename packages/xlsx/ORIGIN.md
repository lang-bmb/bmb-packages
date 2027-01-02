# Origin of the `xlsx` package

Nothing was ported. What the tags mean is from ECMA-376 (SpreadsheetML). It stands on [`quick_xml`](../quick_xml), which reads the XML, and on [`csv`](../csv), whose table it fills. The program is [`xlsx2csv`](../xlsx2csv).

## What it reads

- `xlsx_book`: the sheets of a book with their names, and the files of the archive that its relations lead to.
- `xlsx_sheet`: the texts that the cells of a book share, and the cells of a sheet that hold a value.
- `xlsx_grid`: the row and the column that a name such as `BC12` says, and the table in which the cells stand.

Tags and attributes are known by their names without the prefix, not by their namespaces.

- The table begins at A1 and goes to the last row and the last column in which a cell has a value. So every row has the same number of fields, and a cell with only a format does not count.
- A cell is what the file writes as its value. A number is not rounded and not formatted: **a date is the number of its day**. The value of a formula is the one that the program which wrote the file worked out. A cell of a truth value is `TRUE` or `FALSE`, and an error is its name, as in `#N/A`.
- Of a text, what says how it is read aloud (`rPh`) is left out. An end of a line in the XML is one line feed, as XML wants it. `_x000D_` and the like stay as they are written.
- A cell with no name stands behind the one before it, and a row with no number below the one before it. Cells that do not go on row by row and from left to right, a name that is none, or a number of a shared text that is not there, give an error and no table.

## Contracts

- **`xlsx_grid::table`** gives the table of m rows and n columns for the cells of a sheet, and `holds` says what it is: each cell's text stands byte for byte in the field of its row and its column, every other field is empty, and each row has n fields. With the contract of `csv::write`, whose text is read back as the same table, this goes from the cells to the CSV.
- `xlsx_grid::named` gives the row and the column that a name such as `BC12` says (`names`): letters count as a number of base 26 without a zero, and nothing else may stand in the name.
- `xlsx_sheet::sheet` gives cells that are in order, no two in one place, each in the limits of the format (`good`), which is what `table` asks for.

**What the contracts do not say.** That the text of a cell is the one that stands in the XML: this is tested, not proved. Without a contract are `attribute`, `is`, `named` of `xlsx_sheet`, `kind`, `opens`, `strings`, `sheets`, `or_none`, `target`, `ends`, `path` and `relations`; `gather`, `value`, `share` and `copy` only say that the output does not get shorter.

**What the proof costs.** 45 definitions, 633 obligations, rlimit 6,788,916 (the largest query 599,278), all proved.

**Wrong versions.** `bmb mutate` makes 87 one-place changes of `xlsx_grid` and 318 of `xlsx_sheet`; 25 of each were drawn. The proof refuses 35 and the cases find 12 more. Three give the same answers: two limits of a loop that only ends the reading of a name earlier, and a place that nothing reads.

## Tests

- `tests/cases.txt`: 160 small sheets: most are drawn from the kinds of cells and of texts that the format has, a part of them wrong, and ten stand at a limit or an order that no drawn one had; and what Python gives for each.
- `tests/reference/sheet.py` is the same program with Python's own modules for ZIP, XML and CSV. On 16,000 more drawn sheets and on 1,332 sheets of 1,052 files the two print the same bytes. The files are the tests of the crates `rust_xlsxwriter` and `umya-spreadsheet` and of the Python packages `xlsx2csv` and `python-calamine`. Two more files are no archives, and both refuse them.
- On every fourth of these files the texts and numbers were also compared with what `openpyxl` reads: 3,321 cells, all the same.
- A sheet with 480,000 cells takes 0.28 s, and the Python program 7.0 s.
