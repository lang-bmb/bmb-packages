# Origin of the `zip` package

## Source

- Crate: `zip` 9.10.1 (crates.io), "Library to support the reading and writing of zip files."
- Repository: <https://github.com/zip-rs/zip2>, commit `2751e6df15df32d56d545951ce9a8333bbe2510c` (from the crate's `.cargo_vcs_info.json`).
- Files read: `src/format/find_central_directory.rs`, `src/read/zip_archive.rs`, `src/read/mod.rs` (an entry of the directory), `src/types.rs` (where the data of an entry is), `src/extra_fields/zip64_extended_information.rs`. The format itself is PKWARE's APPNOTE.
- Licence of the origin: `MIT`. Its text is kept unchanged in [`LICENSE-MIT-origin`](LICENSE-MIT-origin). The port itself is under the repository's MIT licence.

## What was ported

| Origin (Rust) | Port (BMB, `src/zip.bmb`) |
| --- | --- |
| `ZipArchive::new` | `directory(s)`, then `entries(s, &d)`; `entry(s, &d, at)` reads one at a time |
| `ZipFile::name_raw`, `compression`, `crc32`, `size`, `compressed_size` | `name` and the fields of `Entry` |
| `ZipArchive::by_index` and reading to the end | `read(s, &d, &entry)` |
| `ZipFile::data_start` | `body`, which also says where the data ends |
| `ZipWriter` | `zip_write::archive(files)` (`src/zip_write.bmb`) |

Data that is stored as it is and deflate are read and written. Encryption and the other methods are not ported, nor is ZIP64 written. The size of an entry is known before its data is read (`size`), and `read` never makes more than that.

## Contracts

- `directory` gives exactly what `opened` says: the last end record whose comment fits in the file, or the ZIP64 record before it, and where the directory begins. Something may stand before the archive, as in a program that unpacks itself.
- `entries` gives the entries as `entry_of` reads each, one behind the other from the directory's beginning to its end, as many as the archive says; otherwise the first thing that is wrong.
- `read` gives the data only when it has the size and the CRC-32 that the directory says, and it is then what `inflate`'s specification of deflate gives for the bytes that are stored, or those bytes themselves. An error says which of the steps failed, and holds the bytes that came before it.

- `zip_write::archive` gives an archive only when `holds` is true of it: read by the specification above, it has as many entries as there were files, and each has the name and gives the data of its file, in their order. This is proved by reading: `check` goes through what was written with `directory`, `entry` and `read` and says whether it is what was asked for, and its answer is proved. So nothing has to be proved of the writing itself. `add`, `both`, `four`, `is_text`, `line`, `low` and `two` have no contract, a mistake in them gives `None` and no wrong archive, and that `None` does not come up is a thing to test. It costs reading once what was written.

Every position is proved to lie inside of the file, whatever the file holds.

**What the contracts do not say.** A name is given as its bytes. Whether it stays inside of a directory must be asked before a file is written under it: `tar::is_inside` does that, and a `\` in a name is a separator on some systems.

**What the proof costs.** 36 definitions, 318 obligations, rlimit 4,687,018 (the largest query 508,278), all proved.

**Wrong versions.** Of the 230 one-place changes `bmb mutate` makes, 40 were drawn: the proof refuses every one. Of `zip_write` 12 were drawn: the proof refuses 2, and the cases find the other 10, as is meant there: a wrong writing gives `None`.

## Differences

The port asks more of an archive than the origin, because two programs that read one file as different archives are a way to hide something from one of them:

- The entries must fill the directory and be as many as its end says. The origin reads as many as the end says and passes over what comes after them.
- What is stored for an entry must lie before the directory. The origin reads deflate data to its own end, also when the size in the directory leads further.
- The origin searches on, for an earlier end record, when the last one leads to nothing. The port says what is wrong with the last one.
- Two entries of one name are both given. The origin keeps one.

An archive in the ZIP64 form with something before it is read; the origin refuses it.

## Tests

- `tests/cases.txt`: 141 archives from Python's `zipfile`, half of them with one or two bytes changed, added or cut off, and some with a field of the directory changed.
- `tests/write.txt`: 50 archives that `zip_write` makes of names and data. Python read each of them, and 400 more, as what was put in, and the origin read 200 as the port does, but for entries of one name.
- `tests/reference` prints what the origin reads, from files or from the lines of the standard input. On 446 archives found on a machine (Java, Python, Go's own tests), with 101,380 entries, 445 are read alike, name, method, size, CRC-32 and data. The other one is from Go's tests, with a directory whose size is wrong, which the port refuses.
- Of 750 archives that `zipfile` made, with a comment, ZIP64 sizes, a data descriptor or something before them, 740 are read alike, and the other 10 are the ZIP64 ones above.
