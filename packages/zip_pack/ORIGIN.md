# Origin of the `zip_pack` program

## Source

- There is no source that was ported. Programs of the kind are Info-ZIP's `zip` and Python's `python -m zipfile -c`. It stands on [`zip`](../zip), which writes the archive and reads it again before it is given, and on [`tar`](../tar) for whether a name stays inside of a directory. [`unzip`](../unzip) is its counterpart.
- Everything here is written for this repository and under its MIT licence.

## What it does

`zip ARCHIVE PATH..` packs the files, and the directories with all that is below them, into a new archive.

- The same files give the same bytes: names stand in the order of their bytes, and no time, no mode and no user is written. The day in each entry is the first that the format knows, 1980-01-01.
- An archive that is there is not written over.
- A path that leads out of the directory where the program runs is refused, so that what is packed can be unpacked.
- When one file can not be read there is no archive.
- A symbolic link, and what is neither a file nor a directory, is left out, and the program says so.
- All files are held in memory. More than ZIP holds without ZIP64 (4 GiB, 65535 entries) is refused.

## Contracts

- That the archive gives back what was read is the contract of `zip_write::archive`.
- Without a contract are `below`, `bytes`, `gather`, `main`, `plain` and `tell`: which files are packed is a thing to compare.

**What the proof costs.** 6 definitions, 37 obligations, rlimit 101,345 (the largest query 10,369), all proved.

## Tests

`tests/reference/files.py ZIP [DIRECTORY..]` packs directories, twice each, and reads the archives with Python's `zipfile`: 7 directories with 450 entries and 7.9 MB are read as they stand on the disk, and the two archives of each are the same. It also asks for a path that leads out, for a file that is not there, and for an archive that is there already, and each is refused with nothing written.
