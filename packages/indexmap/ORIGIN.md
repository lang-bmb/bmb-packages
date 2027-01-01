# Origin of the `indexmap` package

## Source

- Crate: `indexmap` 2.15.0 (crates.io), "A hash table with consistent order and fast iteration."
- Repository: <https://github.com/indexmap-rs/indexmap>, commit `ddc939061a3edc33f5e4d55645b0385631e81dcd` (from the crate's `.cargo_vcs_info.json`).
- Files read: `src/map.rs`, `src/inner.rs`, `src/map/tests.rs`.
- Licence of the origin: `Apache-2.0 OR MIT`. This port uses it under the MIT licence. The origin's texts are kept unchanged in [`LICENSE-MIT-origin`](LICENSE-MIT-origin) and [`LICENSE-APACHE-origin`](LICENSE-APACHE-origin). The port itself is under the repository's MIT licence.

## What was ported

| Origin (Rust) | Port (BMB, `src/indexmap.bmb`) |
| --- | --- |
| `IndexMap<K, V, S>` | `IndexMap<K, V>`; the hash is the key's own (`Key::hash`), not a parameter `S` |
| `new`, `len`, `insert`, `get_index_of`, `contains_key`, `swap_remove` | the same |
| `get(&k) -> Option<&V>` | `get(&k) -> Option<V>`, for values that copy; the others are read at `m.vals[i]` after `get_index_of` |
| `iter`, `keys`, `values`, `get_index(i)` | the fields `m.keys` and `m.vals`, in the order of the entries |

## Contracts

The entries in order, `keys` and `vals`, are the map. The contracts speak of nothing else: `insert` changes the value at the key's place, or adds one entry at the end; `swap_remove` takes one entry out and the last one fills its place; `get`, `get_index_of` and `contains_key` say whether and where the key is. The invariant `sound` holds the rest: the keys are distinct, and every entry is in the hash table where the search for its key passes.

The table is open addressing with linear probing (the origin uses `hashbrown`). Beside each entry the port keeps its distance from its home slot (`dist`), so that the invariant is about all entries and all slots, with no "there is a slot". That is one more word for each entry than the origin has.

That a search ends at a key that is there needs that equal keys have one hash. The trait's `Key::code` is a specification function of the key, so this holds without a law to prove. A type becomes a key by writing `hash` and `code`; numbers (`u64`) and texts (`String`) are keys here.

**Without a contract, on purpose:** `indexmap::mixed` and `indexmap::text` compute hashes. No answer of the map depends on which hash it is, only its speed, so there is nothing to promise.

**Proof cost** (the compiler of 2027-01-01, Z3 4.15.4): 24 definitions, 199 obligations, total rlimit 5,259,668, the largest single query 501,099. The largest is `unlink` (the slots of the entry taken out and of the last one) with 3,250,265; every other definition is below 360,000.

**Wrong versions.** Of the 114 one-place changes `bmb mutate` makes to the version for numbers, 79 give a wrong answer or end the program on the tests below, and the proof refuses every one. 20 are proved and give the same answers: they change the hash or when the table grows, that is only the speed.

## What was changed, and why

- **The hash is fixed.** The origin's default is SipHash with a random key, which an attacker who chooses the keys cannot aim at. Here a number is spread by the last step of SplitMix64. Do not use it for keys an adversary chooses.
- **A removed entry leaves a mark** in the table, which counts as used until the table is built anew or a key is put in its place. (Edition 0.1.0 did not put a key there. One key that came and went among many others then left one more mark each time, and 320,000 steps took 4.2 s; they take 0.03 s now. The contracts had nothing to say about it: they speak of the entries, not of the time.)

## What was left out

The entry API, `shift_remove`, `shift_insert`, sorting, `retain`, `drain`, slices, `IndexSet`, and the optional features.

## Speed

Measured with edition 0.1.0.

One round puts `n` keys in and finds each of them, in microseconds, least of nine runs. The origin with its own hash (SipHash) and with this package's; "sorted" is `std::collections::BTreeMap` of BMB, which moves everything after the new key.

| Keys | n | origin | origin, same hash | this package | sorted |
| --- | --- | --- | --- | --- | --- |
| `u64` | 1,000 | 36 | 22 | 23 | 196 |
| `u64` | 10,000 | 412 | 263 | 584 | 10,003 |
| `u64` | 100,000 | 5,315 | 3,650 | 7,946 | 925,877 |
| `u64` | 1,000,000 | 156,691 | 119,505 | 119,977 | |
| `String` | 1,000 | 91 | 78 | 143 | 2,777 |
| `String` | 10,000 | 861 | 749 | 1,787 | 337,059 |
| `String` | 100,000 | 13,969 | 10,311 | 32,033 | |

With texts the origin keeps each entry's hash beside it and compares texts only when the hashes agree; the port computes hashes again when the table grows and compares the text at every taken slot it passes.

## Tests

`gotgan test` builds `tests/driver.bmb` with the package and runs every case of `tests/reference.txt`: a run of operations as numbers on the standard input, the answer to each, and the entries at the end. The expected output was computed by the origin crate (`tests/reference/`, a Cargo program depending on `indexmap = "=2.15.0"`).

- 14 cases are the sequences of the origin's own tests that use only what was ported, with numbers and with texts as keys.
- 400 cases are pseudo-random runs of up to 3,000 operations, 100 of them with texts as keys, over few keys, many keys, and keys that share their low bits.

Result: 414 passed, 0 failed.
