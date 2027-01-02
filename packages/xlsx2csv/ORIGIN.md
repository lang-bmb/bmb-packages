# Origin of the `xlsx2csv` program

Nothing was ported. It stands on [`zip`](../zip), which reads the archive that an `.xlsx` file is, on [`xlsx`](../xlsx), which reads the sheet in it, and on [`csv`](../csv), which writes the table.

## What it does

`xlsx2csv [-n] FILE [SHEET]` prints a sheet as CSV: the first, or the one that has this name, or this number from 1 on.

- The files in the archive are found as the format says: from `_rels/.rels` to the book, and by the relations of the book to the sheet and to the texts that the cells share.
- What a cell is printed as is said in [`xlsx`](../xlsx/ORIGIN.md): its value as the file writes it, and a date as `2027-01-02`. With `-n` a date is the number that the file holds.
- It ends with 0, or with 2 and a message when the file can not be read or the sheet is wrong. More than 100,000,000 fields are refused.

## Contracts

- That every cell stands in its row and its column and every other field is empty is the contract of `xlsx_grid::table`, and that the CSV is read back as the same table that of `csv::write`.
- Without a contract are `book`, `end`, `led`, `main` and `show`; `part` says that the events it gives are those of its text.

**What the proof costs.** 6 definitions, 78 obligations, rlimit 467,739 (the largest query 32,279), all proved.

## Tests

`../xlsx/tests/reference/sheet.py FILE [SHEET]` is the same program with Python's own modules for ZIP, XML and CSV. On the 1,332 sheets of 1,052 files the two print the same bytes. The files are the tests of the crates `rust_xlsxwriter` and `umya-spreadsheet` and of the Python packages `xlsx2csv` and `python-calamine`. Two more files are no archives, and both refuse them. A sheet with 480,000 cells takes 0.28 s, and the Python program 7.0 s.
