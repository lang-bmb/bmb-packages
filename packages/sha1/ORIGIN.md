# Origin of the `sha1` package

## Source

- Crate: `sha1_smol` 1.0.1 (crates.io), a small SHA-1 without dependencies.
- Repository: <https://github.com/mitsuhiko/sha1-smol>, commit `f9d88bd70e9bd577c7c3afdc6acd0313af605324` (from the crate's `.cargo_vcs_info.json`).
- File read: `src/lib.rs`.
- Licence of the origin: BSD-3-Clause; its text is kept unchanged in [`LICENSE-BSD-origin`](LICENSE-BSD-origin). The port itself is under the repository's MIT licence.
- The shape of the port (the specification by words and rounds, the padding built in memory) is that of the standard library's `std::sha256`.

## What was ported

| Origin (Rust) | Port (BMB, `src/sha1.bmb`) |
| --- | --- |
| `Sha1::from(data).digest().bytes()` | `digest(msg) -> [u8; 20]` |

## Contract

`digest` gives the digest of FIPS 180-4 (`hashed`): the message is padded as section 5.1.1 says, each block of 64 bytes goes through the schedule and the 80 rounds of section 6.1.2, and the 20 bytes are the last hash value, each word with its greatest byte first. The message has fewer than 2^61 bytes (`msg_ok`). Every function has a contract with an `ensures`.

**Proof cost** (the compiler of 2027-01-01, Z3 4.15.4): 14 definitions, 138 obligations, total rlimit 1,537,072, the largest single query 196,454.

**What the proof refuses.** 255 programs were made from the functions by one wrong edit each (a comparison or a condition changed, a number, an index or an operator changed). The proof refuses 253. The other two change the first value of an array whose every element is written before it is read, so they are the same program. Built without the proof and run on the cases, 170 give other answers, 65 stop with a trap, and 20 answer as before (the two among them).

**Speed.** A digest of 256 MB takes about twice the time of the origin, whose rounds are written out by hand.

## What was left out

- `update` and `digest` in steps: the message is given whole, and its padded copy is built in memory. A contract for steps has to speak of the bytes given so far, which the value does not hold.
- The digest as text (`Display`, `FromStr`, `serde`): the package `hex` does this.

SHA-1 is broken: two messages with the same digest have been found. It is here for protocols that ask for it, and not for signatures, passwords or telling apart what an opponent has written.

## Tests

`gotgan test` builds `tests/driver.bmb` with the package and runs 155 cases. `tests/reference.txt` has a drawn message of every length from 0 to 130 and 20 longer ones, whose digests were computed by the origin (`tests/reference/`, a Cargo project of its own).
