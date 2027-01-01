# Origin of the `patch` package

## Source

- There is no source that was ported. What the program reads is the unified form of `diff -u` and the headers that `git diff` puts before it, as git's own documentation has them (`git help diff`, "Generating patch text with -p"). What it is to do with them is what `git apply` (git 2) does; the two are compared, see below. Neither the source of git nor that of GNU `patch`, both under the GPL, was read.
- The hunks are read and applied by the package `diffy`, and a file is changed by `rewrite_file`. The port itself is under the repository's MIT licence.

## What it does

`patch [-p N] [-R] [--check] [-d DIRECTORY] [PATCH]` applies every change of a patch or none. It works out what all files are to hold before it touches one. It makes, removes, moves and copies files as the headers of git say, and applies several changes of one file after the other, each to what the one before has made. It writes a line for each file. It ends with 0, with 1 when the patch does not fit, and then says at which line of it and why, and with 2 when the patch can not be read or the disk refuses.

| Unit | What |
| --- | --- |
| `patch_read` | takes the text apart: the files, their names, where their hunks stand |
| `patch_back` | turns hunks and headers around, for `-R` |
| `patch_plan` | what the files will hold, without touching any |
| `patch_path` | which names a patch may have |
| `patch_disk` | does the plan, and takes back what was done when a step fails |

## Contracts

- **`patch_path::is_inside(name)`** is true exactly for the names that `stays` describes: not empty, no part empty, `.`, `..` or `.git` in letters of any size, and no byte 0. A patch with another name is refused. That no directory on the way is a symbolic link, and the file itself none, is looked at on the disk and not proved.
- **`patch_read::hunk`**, `after`, `line_end`, `number` say where what they read ends. The hunks of a file are applied as `diffy::apply` promises: every line done, in its order, and the rest the same bytes.

The other functions have a contract without an `ensures`: `main::full`, `main::input`, `main::is_led`, `main::known`, `main::refuse`, `main::run`, `main::step`, `main::work`, `patch_args::long`, `patch_args::read`, `patch_args::short`, `patch_back::file`, `patch_back::head`, `patch_back::hunks`, `patch_disk::aside`, `patch_disk::back`, `patch_disk::bytes`, `patch_disk::commit`, `patch_disk::copied`, `patch_disk::failed`, `patch_disk::holder`, `patch_disk::joined`, `patch_disk::make`, `patch_disk::rename`, `patch_disk::renamed`, `patch_disk::said`, `patch_disk::unmade`, `patch_disk::write`, `patch_plan::add`, `patch_plan::applied`, `patch_plan::copied`, `patch_plan::is_there`, `patch_plan::none`, `patch_plan::step`, `patch_plan::sum`, `patch_plan::wrong`, `patch_read::bare`, `patch_read::blank`, `patch_read::both`, `patch_read::close`, `patch_read::copied`, `patch_read::counts`, `patch_read::first`, `patch_read::is_some`, `patch_read::named`, `patch_read::names`, `patch_read::or_empty`, `patch_read::owned`, `patch_read::read`, `patch_read::said`, `patch_read::stripped`, `patch_read::word`. The language has no model of the disk, and the reading of headers and names is tested.

**Proof cost** (the compiler of 2027-01-01, Z3 4.15.4): 64 definitions, 358 obligations, total rlimit 905,532, the largest single query 28,320.

## What is otherwise than in `git apply`

- **The mode of a file** is left as it is, since the standard library can not set it, and the line that the program writes says so. A moved file keeps its mode. `git apply` sets it.
- **Names that change places in one patch** (`a` to `b` and `b` to `a`) are refused.
- **Binary patches** are refused. Without them a patch says only that the files differ.
- **White space at the end of a line** is not remarked on, and nothing is done about it.
- **A copy can not be taken back.**
- **Something is written to standard output**: what becomes of each file.

## Cut off

A file is changed in place, with a copy of its old bytes beside it as long as it is written (`NAME.patch-old`); a file that is removed is put aside first (`NAME.patch-gone`). When a step fails, what was done is taken back, and the message says whether every file is as it was. A program that is killed in the middle can not take anything back: some files are then new and some old, but each of them stands whole, in itself or in the copy.

**What the proof refuses.** Of 40 programs made by one wrong edit each in the units beside `main` (`tools/mutants`), the proof refuses 20 and the stored cases find 12 more. Of the 8 that give the same answers 6 are in the reading of the arguments, which the stored cases do not go through and `tests/reference/files.py` does in part, 1 is in the taking back of a failed step, which only the runs with failing steps reach, and 1 makes no difference.

## Tests

`gotgan test` applies the patches of `tests/cases.txt` in memory: 43 written by hand, for each header and each refusal.

`tests/reference/files.py PATCH` gives the program and `git apply` the same 45 patches and compares what the directories hold and whether it was refused, and looks at three ways over a symbolic link. Then it applies a patch of five files again and again while another step fails each time, all steps from one on, or the program is killed there: in 357 runs no file was lost, and what the program said was so.

`tests/reference/commits.py PATCH REPOSITORY SEED COUNT` applies what the commits of a repository changed, or takes it back, with both programs, two in five times after lines were put in or taken out. Of 604 patches from the commits of three repositories 470 were applied and the others refused, by both alike, and the files were the same.
