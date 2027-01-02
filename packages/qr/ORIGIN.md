# Origin of the `qr` package

Nothing was ported. The program stands on `qr_code`, which makes the squares, and on `png`, which writes the file.

## The program

`qr [-l L|M|Q|H] TEXT [PNG]` prints the text as a QR code, or writes it as the new file PNG.

- The level says how much of the code may be lost: about 7, 15, 25 or 30 in a hundred. It is at least L; a higher one is taken when the code does not grow by it.
- Four light squares stand around the code, as the standard asks.
- Printed, a character is two squares, one above the other, light where the terminal writes: a code can be scanned from a terminal with light letters on a dark ground.
- In the file a square is 8 by 8 pixels of 8 bits of grey.
- A file that is there already is not written over.
- It ends with 0, or with 2 and a message: no room for the text, a level that is none of the four, or a file that can not be made.

## Contracts

- **`qr_picture::paint`**: each pixel has the shade of its square (`is_painted`), and there are as many as the code with its edge has.
- With the contracts of the two packages: the squares say the text that was given, and the file is read as the picture that was painted.
- Without an `ensures` in the contract are `dark`, `print` and `shade` of `qr_picture`, and `end`, `file`, `main` and `text` of `main`, which only hand on.
- **Not proved**: what is printed in the terminal (`print`), and the shade of a single square, which is to be read in `dark` and `shade`. Both are compared with the tests.

## Tests

- `tests/cases.txt`: 60 texts at the four levels, what is printed and the runs of pixels of the picture. The answers are drawn by `tests/reference` from the squares of the crate `qrcodegen` 1.8.0.
- `tests/reference SEED N MAX QR DIR` runs the program itself and has the crate `png` 0.18.1 read the files it writes. 400 more texts were drawn alike, and 200 runs of the program printed and wrote the same code.
- Another reader of QR codes (the crate `rqrr`) read four files of the program as the texts that were put in.
