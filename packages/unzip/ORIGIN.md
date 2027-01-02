# Origin of the `unzip` program

## Source

- There is no source that was ported. Programs of the kind are Info-ZIP's `unzip` and Python's `python -m zipfile`. It stands on [`zip`](../zip), which reads the archive, and on [`tar`](../tar) for whether a name stays inside of a directory.
- Everything here is written for this repository and under its MIT licence.

## What it does

`unzip ARCHIVE [DIRECTORY]` unpacks the archive into the directory, `-t` tests every entry and writes nothing, and `-l` lists the entries.

- An entry whose name leads out of the directory (`../x`, `/x`), has a `\` in it or is not UTF-8 is not written. The others are, and the program ends with 1.
- No file that is there is written over.
- An entry is written only after all of its data was read and has the size and the checksum that the archive says.
- Every entry is a file or a directory. A symbolic link in an archive becomes a file that holds where it leads, so no later entry is written through it. A link that stands in the directory before the program runs is followed.
- Modes and times are not set.
- In a name that is shown, a byte that would steer a terminal is a `?`.

## Contracts

- **`unzip_path::path`** gives a path only for a name of which `tar::stays` holds, and it is then the directory, a `/` and the name, and nothing else. `put` writes only to what it gave; that it does is to be read in `one`.
- Without a contract are `end`, `main`, `one`, `options`, `parent`, `put`, `shown`, `tell` and `why`: what they write to the disk and the screen no contract speaks of.

**What the proof costs.** 11 definitions, 45 obligations, rlimit 195,155 (the largest query 23,120), all proved.

**Wrong versions.** `bmb mutate` makes 11 of `unzip_path`; the proof refuses every one.

## Tests

`gotgan test` asks for the path of 16 names.

`tests/reference/files.py UNZIP [ARCHIVE..]` unpacks archives and compares the files with what Python's `zipfile` reads. Of 419 archives found on a machine 414 are unpacked alike, with 41,678 files. The other five are tests of Go's: two that `zipfile` does not read, one with a name whose letters `zipfile` reads in another code, one that has a file and a directory of one name, and one that holds another archive in the comment behind it, which the two programs choose between differently. It also makes eight archives that mean harm, by names that lead out, by a link, and by a file that is there already, and none of them does.
