# Origin of the `chunked_transfer` package

## Source

- Crate: `chunked_transfer` 1.6.0 (crates.io), "Encoder and decoder for HTTP chunked transfer coding (RFC 7230 § 4.1)".
- Repository: <https://tangled.org/rwell.org/rust-chunked-transfer>, commit `8f141a44fc05ee7bc9ca96f97f4e56c7b2d43764` (from the crate's `.cargo_vcs_info.json`).
- Files read: `src/lib.rs`, `src/decoder.rs`, `src/encoder.rs`; also those of 1.5.0.
- Licence of the origin: `MIT OR Apache-2.0`. The texts are kept unchanged in [`LICENSE-MIT-origin`](LICENSE-MIT-origin) and [`LICENSE-APACHE-origin`](LICENSE-APACHE-origin). The port itself is under the repository's MIT licence.

## What was ported

| Origin (Rust) | Port (BMB, `src/chunked_transfer.bmb`) |
| --- | --- |
| `Decoder::new` | `start` |
| `Decoder`'s `Read::read` | `feed`, which takes a piece of the text and puts its data at the end of a buffer |
| `Decoder::remaining_chunks_size` | `data_left` |
| reading to the end (`read_to_end`) | `decode`, for a text that is there as a whole |
| `Encoder::with_chunks_size` with `Write::write_all`, and its end | `encode` |
| `Encoder`'s sending of a chunk, `Drop` | `write` and `finish`, for a body that comes in parts |

## Contracts

- The decoder is a machine that takes one byte at a time (`step`), and every contract speaks of it: where it stands after a text (`after`), how many bytes of the body the text has given (`given`), and which (`holds`).
- `feed` stands where the machine stands after what it read, and puts exactly the body's bytes of it at the end of the buffer. It reads all of its piece, or up to the byte with which the body ends or the text is found to be none.
- **Where the text is cut does not matter** (`joined`, `piece`): the pieces read one after the other give what the whole text gives.
- `encode` writes a text that carries the body and nothing after it (`carries`), in chunks of at most the size asked for (`within`, `limit`). **`decode` reads it as that body, up to its last byte** (`trip`, `is_read`).
- `write` writes whole chunks that hold the bytes given to it, so that a body can be written part by part (`follow`), and `finish` ends it.

Every function has a contract with an `ensures`.

**Proof cost** (the compiler of 2026-12-31, Z3 4.15.4): 46 functions and lemmas, 535 obligations, total rlimit 11,980,680, the largest single query 502,314.

**Wrong versions.** 231 versions with one change each were tried. The proof refuses 225, among them every one whose output on 20,000 lines differs. The six that are proved behave the same: a boundary that both sides treat alike (`size >= 4294967295`, `m <= ..`), or one digit more whose value is then 16, which is none.

## What was changed, and why

- The port reads and writes buffers, not streams: the caller reads the text from where it comes and gives it to `feed`. So there is no error of a source or an output, and a text that has ended too early shows in `is_over`: it says that more should follow.
- `write` sends its bytes at once, in chunks of at most the size. The origin keeps a last part that does not fill a chunk until more comes. Who wants larger chunks gathers the bytes first.
- Trailer fields after the last chunk are not read, as in the origin: such a text is none.

There is no other difference: 400,000 lines drawn at random, 299,559 texts in pieces of 1 to 9 bytes and 100,441 bodies to write in chunks of 0 to 19, are the same, with the place at which reading ends. The first version of the port to be proved had no difference either.

## Speed

A body of 65,536 bytes; microseconds for each, best of 9 runs.

| Work | Origin | Port |
| --- | ---: | ---: |
| write, chunks of 8192 | 4.1 | 3.3 |
| read them | 4.7 | 2.9 |
| write, chunks of 20 | 163 | 39 |
| read them | 80 | 69 |

The port makes a chunk in the place where it goes; the origin makes it in a buffer of its own and copies it.

## Tests

`gotgan test` builds `tests/driver.bmb` with the package, proved with it, and runs 100 cases of 20 lines each, drawn at random. The expected output was computed by the origin crate (`tests/reference/`, a Cargo program depending on `chunked_transfer = "=1.6.0"`).
