# Origin of the `fluent_uri` package

## Source

- Crate: `fluent-uri` 0.4.1 (crates.io), "A generic URI/IRI handling library compliant with RFC 3986/3987."
- Repository: <https://github.com/yescallop/fluent-uri-rs>, commit `d9a6a20614f34b00476837eb8904fb01ca3e54df` (from the crate's `.cargo_vcs_info.json`).
- Files read: `src/parse.rs`, `src/imp.rs`, `src/component.rs`, `src/pct_enc/table.rs`, `src/resolve.rs`.
- Licence of the origin: MIT. The text is kept unchanged in [`LICENSE-MIT-origin`](LICENSE-MIT-origin). The port itself is under the repository's MIT licence.

## What was ported

| Origin (Rust) | Port (BMB, `src/fluent_uri.bmb`) |
| --- | --- |
| `UriRef::parse` | `read`: the positions of the parts, or nothing |
| `scheme`, `authority`, `path`, `query`, `fragment` | the positions in `Parts`, with which the user of the package cuts the text |
| `Authority::userinfo`, `host`, `port` | the same |
| `UriRef::resolve_against` | `fluent_uri_resolve::resolve` |
| `ResolveError` | `Refusal`, with one more for a base without a scheme (the origin has another type for that) |
| `Authority::host_parsed` | `kind`: a registered name, an IPv4 address, an IPv6 address or a later version, without the address as a number |

## Contracts

- `read` gives nothing exactly when the text is no URI reference (`valid`). `valid` is RFC 3986 written down: which bytes each part may hold, `%` with two hexadecimal digits, and the forms of an IPv4 address, of an IPv6 address with one `::` at most, and of an address of a later version.
- When it gives the parts, they are the only ones (`parted`): the fragment begins at the first `#`, the query at the first `?` before it, the scheme ends at the first `:` if no `/` stands before it, the path begins at the first `/` after the authority, the host after the first `@` and it ends at the `:` of the port.
- The parts stand in the text one after the other (`ordered`), so each can be cut out of it without a check.
- `resolve` gives the address that a reference has against a base (`resolved`): which of the two texts each part comes from (RFC 3986 section 5.2.2), the path without the segments `.` and `..` (`tidied`), and every byte of the result in its place. It gives nothing exactly when the base has no scheme or has a fragment, or is like `mailto:a` while the reference is more than a fragment; where more than one of these holds, it names the first.
- Which segments of a path stay is told from the end: `..` takes away one name before it (`above`), and a name stays when nothing after it takes it away. The RFC tells the same with a buffer that grows and shrinks.

Every function has a contract with an `ensures`.

**Proof cost** (the compiler of 2026-12-31, Z3 4.15.4): 63 functions, specification functions and lemmas, 904 obligations, total rlimit 5,921,804, the largest single query 356,184.

**Wrong versions.** `bmb mutate` makes about a thousand one-place changes of the functions of `fluent_uri`; half of them change one entry of the table of bytes, and of those one in eight was tried. Of the 543 tried, the proof refuses 491. The other 52 change a table entry to a value that gives the same answers. Of the 253 changes in `fluent_uri_resolve` it refuses 251; the other two change the byte that a new buffer is filled with before every place of it is written.

## What was changed, and why

- **Positions instead of an object.** The origin keeps the text and the positions together and gives each part as text. Here the text stays with its owner, and the positions are what the contract speaks of.
- **Bytes instead of text.** The origin takes a `str`. An address holds ASCII only, so every other byte is refused all the same.

There is no other difference: 1,000,000 lines made at random from the parts that matter, 235,373 of them addresses, are read alike, and 500,000 pairs of a base and a reference are resolved alike. Like the origin, `resolve` differs from the RFC's text in four things: `%2E` is a dot, a last segment `..` of the base's path is not dropped before the reference is added, and `/.` is put before a path that would begin with `//` where no authority stands, and a base like `mailto:a` refuses references to which the RFC would give an address.

## What was left out

`Uri` (a reference with a scheme), IRIs (RFC 3987), building and normalising, the choice to refuse a `..` that has nothing to take away, and an address of the host as a number.

## Speed

A few texts read 20,000 times; nanoseconds for one text, best of 9 runs.

| | origin | this package |
| --- | --- | --- |
| six plain addresses, such as `https://user@example.org:8080/path/to/some/file.html` | 58 | 88 |
| four with IP addresses and many `%`, such as `http://[::ffff:192.0.2.1]:443/` | 71 | 106 |

A base and eight references (`speed`, `../images/logo.png`, `?lang=ko`), one resolved: 138 ns, and 115 ns in the origin.

The port reads a text once to find where the parts are and once more to look at the bytes of each.

## Tests

`gotgan test` builds `tests/driver.bmb` with the package and runs 172 cases of up to 50 lines or pairs each: the examples of RFC 3986, every ASCII byte in ten places, and 4,000 lines at random; and pairs of a base and a reference, 232 from the examples of the RFC and 3,000 at random. The expected output was computed by the origin crate (`tests/reference/`, a Cargo program depending on `fluent-uri = "=0.4.1"`).
