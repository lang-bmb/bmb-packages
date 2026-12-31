# Origin of the `fluent_uri` package

## Source

- Crate: `fluent-uri` 0.4.1 (crates.io), "A generic URI/IRI handling library compliant with RFC 3986/3987."
- Repository: <https://github.com/yescallop/fluent-uri-rs>, commit `d9a6a20614f34b00476837eb8904fb01ca3e54df` (from the crate's `.cargo_vcs_info.json`).
- Files read: `src/parse.rs`, `src/imp.rs`, `src/component.rs`, `src/pct_enc/table.rs`.
- Licence of the origin: MIT. The text is kept unchanged in [`LICENSE-MIT-origin`](LICENSE-MIT-origin). The port itself is under the repository's MIT licence.

## What was ported

| Origin (Rust) | Port (BMB, `src/fluent_uri.bmb`) |
| --- | --- |
| `UriRef::parse` | `read`: the positions of the parts, or nothing |
| `scheme`, `authority`, `path`, `query`, `fragment` | the positions in `Parts`, with which the user of the package cuts the text |
| `Authority::userinfo`, `host`, `port` | the same |
| `Authority::host_parsed` | `kind`: a registered name, an IPv4 address, an IPv6 address or a later version, without the address as a number |

## Contracts

- `read` gives nothing exactly when the text is no URI reference (`valid`). `valid` is RFC 3986 written down: which bytes each part may hold, `%` with two hexadecimal digits, and the forms of an IPv4 address, of an IPv6 address with one `::` at most, and of an address of a later version.
- When it gives the parts, they are the only ones (`parted`): the fragment begins at the first `#`, the query at the first `?` before it, the scheme ends at the first `:` if no `/` stands before it, the path begins at the first `/` after the authority, the host after the first `@` and it ends at the `:` of the port.
- The parts stand in the text one after the other (`ordered`), so each can be cut out of it without a check.

Every function has a contract with an `ensures`.

**Proof cost** (the compiler of 2026-12-31, Z3 4.15.4): 32 functions, specification functions and lemmas, 331 obligations, total rlimit 2,002,501, the largest single query 356,184.

**Wrong versions.** `bmb mutate` makes about a thousand one-place changes of the functions here; half of them change one entry of the table of bytes, and of those one in eight was tried. Of the 543 tried, the proof refuses 491. The other 52 change a table entry to a value that gives the same answers.

## What was changed, and why

- **Positions instead of an object.** The origin keeps the text and the positions together and gives each part as text. Here the text stays with its owner, and the positions are what the contract speaks of.
- **Bytes instead of text.** The origin takes a `str`. An address holds ASCII only, so every other byte is refused all the same.

There is no other difference: 1,000,000 lines made at random from the parts that matter, 235,373 of them addresses, are read alike.

## What was left out

`Uri` (a reference with a scheme), IRIs (RFC 3987), building, normalising and resolving, and an address of the host as a number.

## Speed

A few texts read 20,000 times; nanoseconds for one text, best of 9 runs.

| | origin | this package |
| --- | --- | --- |
| six plain addresses, such as `https://user@example.org:8080/path/to/some/file.html` | 58 | 88 |
| four with IP addresses and many `%`, such as `http://[::ffff:192.0.2.1]:443/` | 71 | 106 |

The port reads a text once to find where the parts are and once more to look at the bytes of each.

## Tests

`gotgan test` builds `tests/driver.bmb` with the package and runs 107 cases of up to 50 lines each: the examples of RFC 3986, every ASCII byte in ten places, and 4,000 lines at random. The expected output was computed by the origin crate (`tests/reference/`, a Cargo program depending on `fluent-uri = "=0.4.1"`).
