# Origin of the `csv2xlsx` program

Nothing was ported. It stands on [`csv`](../csv), which reads the table, on [`xlsx`](../xlsx), which writes it as the XML of a sheet, and on [`zip`](../zip), which writes the archive. [`xlsx2csv`](../xlsx2csv) is the way back.

## What it does

`csv2xlsx CSV XLSX [SHEET]` writes a CSV file as a new `.xlsx` file with one sheet, which has the name SHEET or `Sheet1`.

- What a field becomes is said in [`xlsx`](../xlsx/ORIGIN.md): a number when it is written as a number would be written again, and text in every other case. So `007`, `1.50`, `1e5`, a date and `=A1+1` stay as they are, as text; nothing becomes a formula.
- The same table gives the same bytes: no time and no name of a program goes into the file.
- It ends with 0, or with 2 and a message: when a file can not be read or written, when XLSX is there already, when a sheet may not have the name, and when a sheet can not hold the table. It never writes over a file.

## Contracts

None of its own: `end`, `item` and `main` are without a contract. What it stands on has them: the table is the one that the specification of CSV gives, each character of a field is read back from the XML as itself (`quick_xml_escape::escape`), and the archive reads back as its files (`zip_write::archive`).

**What the proof costs.** 3 definitions, 10 obligations, rlimit 46,463 (the largest query 20,468), all proved.

## Tests

1,550 drawn tables, with every kind of field that could be taken for something else, were written and read back by `xlsx2csv`: each gave the same table, less the empty fields at the ends of rows and the empty rows at the end. `openpyxl` reads the same value in each of their cells. A table of 60,000 rows and 8 columns takes 0.3 s.
