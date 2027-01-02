# Origin of the `png` package

## Source

- Crate: `png` 0.18.1 (crates.io).
- Repository: <https://github.com/image-rs/image-png>, commit `2a3f980245e3ae38b82ade96533e7b450e8477bb` (from the crate's `.cargo_vcs_info.json`).
- Files read: `src/filter/mod.rs` (the choice of a filter). The rest follows the standard (ISO/IEC 15948, the same text as the W3C recommendation).
- Licence of the origin: `MIT OR Apache-2.0`. Its texts are kept unchanged in [`LICENSE-MIT-origin`](LICENSE-MIT-origin) and [`LICENSE-APACHE-origin`](LICENSE-APACHE-origin). The port itself is under the repository's MIT licence.

The compressed data is read by the package [`inflate`](../inflate) and made by [`deflate`](../deflate), as the origin leaves it to `fdeflate` and `flate2`.

## What was ported

| Origin (Rust) | Port (BMB) |
| --- | --- |
| `Decoder::read_info` | `png::open(file)`: where the parts are, what the file says of its picture, and the packed data |
| `Reader::next_frame`, without transformations | `png::picture(head, packed)`: the filtered lines and the picture, of a file that is not interlaced |
| the same of an interlaced file (`Adam7Info`, `expand_interlaced_row`) | `png_lace::picture(head, packed)`: the lines, the seven passes and the picture; `png_lace::samples` gives the picture of either kind |
| `Encoder::write_header`, `Writer::write_image_data` | `png_write::encode(head, palette, picture)` |
| `Filter::Adaptive` | `png_filter::best`: the same filter for each line |
| the chunks that the origin names | `png_chunks::find` and `png_chunks::body`: the first part with a name, and its bytes |

## Contracts

- **Which parts a file has** (`png_chunks::is_file`): the eight bytes of the signature, then parts one behind the other, each with the CRC-32 of its name and bytes, the last and no other named `IEND`. `chunks` refuses a file exactly when there is no such row (`is_told`).
- **What the picture is** (`png::is_picture`): the parts named `IDAT` put together are zlib data that gives the lines by the specification in `inflate`, and each byte of the picture is the filtered byte plus what the filter of its line guesses from the bytes around it (`png_filter::is_lines`, §9 of the standard).
- **There is one such picture.** The lemma `png_filter::lines_one`: two pictures that the same lines stand for are the same.
- **An interlaced picture** (`png_lace::is_laced`): the lines are those of seven pictures one behind the other with nothing left over, each of them what its lines stand for (`are_passes`), and each byte of the whole picture is put together from the pass that has its pixels (`is_woven`, which names the function `whole` that reads one byte; where a pixel lies in its pass is the table of §8.2 of the standard, written there once and not proved against another statement).
- **What is written is read back** (`png_write::is_read`): `open` and `picture` give the head and the picture that were put in. `encode` reads the file that it made before it gives it, so it takes the time of both; it gives none when what it reads is not the same. No picture is known for which this happens.
- `png_zlib::compress` gives zlib data that `inflate` reads as what was put in (`is_zlib`); this is proved without reading it.

**Not proved.** That `open` and `picture` give a picture whenever the file has one: which error they give is tested. `png_write::part` has a contract without an `ensures`: what it writes is read back by `encode`.

**Without an `ensures` in the contract** are also `png_lace::byte`, `place`, `sample` and `whole`. They are the statement itself: `is_woven` says that each byte of the picture is what `whole` gives, and whoever wants to know what that is reads these four.

**Proof cost** (the compiler of 2027-01-02, Z3 4.15.4): 78 definitions, 858 obligations, total rlimit 8,661,113, the largest single query 501,889.

## What was changed, and why

- **The file is in memory**, and the picture is given as a whole.
- **A file with more or less data than its lines take is refused.** The origin takes the first lines of data that gives more.
- **Every part has to have its checksum right.** The origin passes over a part that a reader may leave out (a text, a time) when its checksum is wrong, unless it is asked not to (`set_skip_ancillary_crc_failures`).

## Comparison with the origin

`tests/cases.txt` holds 450 questions and the origin's answers, made by `tests/reference`: files of all 15 kinds of samples and six ways to filter, a quarter of them with one bit changed, and the filtered lines that the origin's encoder writes for a picture; 150 are interlaced files of all 15 kinds, put together by the reference program because the origin writes none. Beyond these, 4,500 more and 4,000 interlaced ones were asked and all answers are the same, and the origin reads 1,500 files written here as the pictures that were put in.

**Speed.** A picture of 1600 by 1200 pixels (8 bits, red, green, blue and alpha, every filter; 2.0 MB) is read in 0.05 s, the origin takes 0.03 s. Two thirds of the work is taking the filters off, byte by byte.

**Wrong versions.** Of the 878 one-place changes `bmb mutate` makes, 40 were drawn: the proof refuses 28 and the cases find 10 more. One gives the same answers: a file of exactly 33 bytes is refused with another reason. One was not seen because no interlaced case was more than 12 pixels high; the cases are higher since.

## What was left out

Writing interlaced pictures (the origin has none either; `png::picture` refuses to read one with `Reason::Laced`, `png_lace` reads it), animations, the transformations of samples, and a meaning for the parts other than `IHDR`, `IDAT` and `IEND`.
