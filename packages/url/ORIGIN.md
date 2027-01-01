# Origin of the `url` package

## Source

- Crate: `url` 2.5.9 (Rust), "URL library for Rust, based on the WHATWG URL Standard".
- Repository: <https://github.com/servo/rust-url>, read as published on crates.io.
- Files read: `src/parser.rs`, `src/host.rs`, `src/lib.rs` (its public functions), `tests/urltestdata.json`, `tests/expected_failures.txt`.
- The rules are those of the [URL standard](https://url.spec.whatwg.org/) of the WHATWG as it stands on 2027-01-01, with UTF-8 as the encoding.
- Licence of the origin: MIT or Apache-2.0; taken under MIT, kept unchanged in [`LICENSE-MIT-origin`](LICENSE-MIT-origin). The port itself is under the repository's MIT licence.

## What was ported

| Origin (Rust) | Port (BMB) |
| --- | --- |
| `Url::parse(s)` | `url::parse(s)` |
| `base.join(s)` | `url::join(&base, s)` |
| `as_str()`, `Display` | `url::write(&u)` |
| `scheme()`, `username()`, `password()`, `host_str()`, `port()`, `path()`, `query()`, `fragment()` | the fields of `url::Url` |
| `default_port` | `url::usual_port(scheme)` |
| `ParseError` | `url_host::Reason` |

The origin keeps the text and the places of the parts in it, and reads with one machine of states as the standard does. Here the parts are texts of their own, and the text is cut first: at the first `#`, at the first `?` before it, behind the scheme. What is left is a host and a path.

Left out: setting a part of an address that is there, the origin of an address, the paths of files of the system, and `Url::options`. Pairs of a query are `form_urlencoded`.

Where the origin is not the standard of today, this package follows the standard:

- a host of an address of a file stays when a disk or a path is joined to it, and slashes at the start of the path of a file stay;
- `\` is a letter like others in an address of an unknown kind;
- the last space of a path that is one text is `%20` before a query or a fragment;
- an ASCII host is taken as it is in small letters, also when a label with `xn--` says nothing in Punycode;
- three slashes or more before the host of a base's scheme lead to a host (`///example.org` against `http://example.org/`).

## Contracts

- **`url::parse`, `url::join`**: every address they give is `is_url`. Its scheme is a small letter, then small letters, digits, `+`, `-`, `.`. Each part holds only bytes that cannot be taken for its end: no `@`, `:`, `/` in a name or password, no byte of `is_barred` in a host without brackets, no `?` or `#` in a path, no `#` in a query, no control or byte beyond ASCII anywhere. And no name of the path is `.` or `..`, also not written as `%2e`: the path does not lead out of its root (`url_path::is_settled`).
- **`url_path::settled`** gives a path with that property for every text.
- **`url_letters::push`** appends the byte itself when the part holds it, and else `%` and two digits; `is_in` is the table of the standard.
- **`url_v4::parse`** gives exactly the address that the standard gives (`is_address` of `sum`): one to four parts in base 8, 10 or 16, the last one filling what is left. **`ends_in_number`** is exactly `ends_so`.
- **`url_v6::longest`** is the longest run of zeros, and the first of those as long (`is_longest`).

Without a contract is how the parts are found, beyond the above: `kind`, `is_special`, `is_file`, `usual_port`, `port`, `stem`, `at_disk`, `is_one_text`, and the writing `write`; for hosts `url_v4::write`, `url_v6::parse`, `url_v6::quad`, `url_v6::hex`, `has_percent`, `is_ascii`, `small`. These are compared, see below.

**Proof cost** (the compiler of 2027-01-01, Z3 4.15.4): 78 definitions, 907 obligations, total rlimit 8,283,708, the largest single query 407,222.

**What the proof refuses.** Of 20 programs made by one wrong edit each, the proof refuses 19 in `url_v4`, 17 in `url_path`, 10 in `url_host` and 7 in `url`, which holds the steps without a contract. The cases find 25 of the other 27; two give the same answers (a control that was cut away before, and the length 2^64 - 1).

## Speed

1,000,000 addresses, a quarter of them joined to a base, each read and written with its parts, one machine, user seconds: 2.03 here, 1.86 with the origin.

## Tests

`gotgan test` asks for all 869 tests of the web platform in the origin's `tests/urltestdata.json`, and one of its own. `tests/reference/wpt.py` compares each with what the file says of the whole and of ten parts: none differs, but for 8 that refuse a host with a spoiled `xn--`, which the standard has since taken back. The origin itself differs in 47.

`tests/reference/random_.py` puts addresses together from the pieces that the standard names and spoils those of the tests, and asks others the same. `whatwg-url` 17.3.2, the reference implementation in JavaScript, gives the same answer and the same parts for all of 200,000 addresses, six in ten of them refused by both. The origin and Node.js 22 each differ in about 2 of 100, for the reasons above and some of their own. Each answer, read again, says itself.
