# Origin of the `qr_code` package

## Source

- Crate: `qrcodegen` 1.8.0 (crates.io).
- Repository: <https://github.com/nayuki/QR-Code-generator>, commit `720f62bddb7226106071d4728c292cb1df519ceb` (from the crate's `.cargo_vcs_info.json`).
- File read: `src/lib.rs`, all of it. The reading follows the standard (ISO/IEC 18004).
- Licence of the origin: MIT. Its text, from the head of the file, is kept in [`LICENSE-MIT-origin`](LICENSE-MIT-origin). The port itself is under the repository's MIT licence.

## What was ported

| Origin (Rust) | Port (BMB) |
| --- | --- |
| `QrCode::encode_text`, `encode_binary` | `qr_code::encode(text, level)` |
| `QrSegment::make_segments` and its three kinds | `qr_code_text::kind`, `words` |
| `add_ecc_and_interleave` | `qr_code_words::cut`, `woven` |
| `reed_solomon_*` | `qr_code_mend` |
| `draw_*`, `apply_mask` | `qr_code_grid`, `qr_code::draw` |
| `get_penalty_score` | `qr_code_score` |
| nothing | `qr_code_read::text`: what an undamaged code says |

## Contracts

- **What is written is read back** (`qr_code::is_read`): `qr_code_read::text` gives the text that was put in, from the squares alone. `encode` reads the squares that it made before it gives them; it gives none when it reads something else. No text is known for which this happens.
- **The code mends** (`qr_code_mend::is_whole`): each block of words, as a polynomial over the field of 256 numbers, is 0 at the first powers of 2, as many as there are words that mend it. That is what a reader uses to find and mend what is lost. `cut` gives no block for which this does not hold.
- The version is one of the 40, the squares are as many as it has, and the level is at least the one asked for (`qr_code::is_code`).
- **No smaller version has room** (`qr_code::is_best`): the text has room in the version at the level, in no smaller one at the level asked for, and in this one at no higher level. Room is what `holds` counts: the bits of the text, its length and its kind against the words of the version.

**Not proved.** That a text which has room gets a code, that the squares which every code has are where the standard puts them, and that the mask is the one which is easiest to read: these are compared with the origin.

**Without an `ensures` in the contract**, and why:

- `qr_code::holds` and `qr_code_read::text`, `unwoven`, `words`: contracts of other functions name them, and they are what those mean.
- `qr_code::written`, `qr_code_grid::places`, `qr_code_text::eight`, `pack`, `push`, `words` and `qr_code_words::woven`, steps of the writer: no contract is needed, because the code is read before it is given.
- `qr_code_grid::at`, `bit`, `dark`, `lines`, `turns`, `qr_code_mend::times`, `qr_code_text::letter`, `text` and `qr_code_words::unwoven`, `word`, whose contract would say what the body says: single squares, the product in the field, single letters and words.
- `qr_code_score::alike`, `line`, `score`: the contract of `mask` does not say that the best one was taken, so nothing rests on them. They are compared with the origin.

**Proof cost** (the compiler of 2027-01-02, Z3 4.15.4): 61 definitions, 892 obligations, total rlimit 3,390,148, the largest single query 416,109.

## Comparison with the origin

`tests/cases.txt` holds 294 texts and the origin's codes, made by `tests/reference`: digits, the 45 letters, printable text and any bytes, at each level, lengths up to the largest version, and each sign that stands beside the 45 letters and the digits. 2,000 more were compared square by square, with all 40 versions and all 8 masks among them, and are the same. Another reader (the crate `rqrr`) was given four codes as PNG files and read the texts that were put in.

**Wrong versions.** 40 of the one-place changes `bmb mutate` makes were drawn: the proof refuses 16 and the cases find 21 more. Of the three that are left, one took `[` for one of the 45 letters, which no case asked; the last 38 cases were added for it. The other two are bounds that no version comes to.

## What was left out

Choosing the version, the mask or the segments by hand, and Kanji and ECI segments. The reader takes only codes that nothing has damaged and of one segment.
