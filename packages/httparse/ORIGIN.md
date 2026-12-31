# Origin of the `httparse` package

## Source

- Crate: `httparse` 1.10.1 (crates.io), "A tiny, safe, speedy, zero-copy HTTP/1.x parser".
- Repository: <https://github.com/seanmonstar/httparse>, commit `9f29e79f9832dbd0ae5220acb17c1866745bdecd` (from the crate's `.cargo_vcs_info.json`).
- Files read: `src/lib.rs`, `src/iter.rs`, `src/macros.rs`.
- Licence of the origin: `MIT OR Apache-2.0`. The texts are kept unchanged in [`LICENSE-MIT-origin`](LICENSE-MIT-origin) and [`LICENSE-APACHE-origin`](LICENSE-APACHE-origin). The port itself is under the repository's MIT licence.

## What was ported

| Origin (Rust) | Port (BMB, `src/httparse.bmb`) |
| --- | --- |
| `Request::parse` | `request` |
| `Response::parse` | `response` |
| `parse_chunk_size` | `chunk_size` |
| `parse_headers` | `headers` |
| `Status::Complete`, `Status::Partial`, `Err` | `Read::Whole`, `Read::Part`, `Read::Bad`, which also says after which byte the answer was settled |
| `Header` and the slices of a `Request` | `Header` and `Span`: positions in the bytes that were read, so nothing is copied |

The settings are those the origin starts from.

## Contracts

- `Whole`: the parts stand where the answer says and nothing else stands in the head (`is_request`, `is_response`, `is_block`, `is_chunk`). A name is a token, a value has no blanks around it and no control character but tabs, each header line starts where the one before it ends, and an empty line ends the head at `end`.
- `Part`: the bytes are the start of a head (`open`): no byte so far is one that a head cannot have there, and the head has not ended.
- `Bad(fault, at)`: the byte before `at` is the first that no head can have there, and `fault` names the part it stands in (`dead`); or the target before it is not UTF-8 (`garbled`); or one header line more than `max` ends there (`crowded`).
- Of two reasons the one that ends first is given: `Part` and the other faults are given only where at most `max` header lines have ended and no target that is not UTF-8 has (`blameless`).
- `request_is_done`, `response_is_done` and `block_is_done`: bytes that hold a head are read to its end. So where the answer is `Bad` for a byte, or `Part`, there are no parts that would make the bytes a head.
- `settled`: that stays so whatever bytes follow. A caller that gets `Bad` need not read on, and one that gets `Whole` gets the same head when more has come.
- `request_only`: bytes hold one head of a request and no other: the same method, target, version and end, and the same headers (`same_header`; of an empty value it is not said where it stands). `request_later`: the head stays when more bytes come. So another package can prove things about whatever this one answers.

**Proof cost** (the compiler of 2026-12-31, Z3 4.15.4): 91 definitions, 1,118 obligations, total rlimit 86,599,570, the largest single query 2,367,072.

**Wrong versions.** Of the 715 one-place changes `bmb mutate` makes, 443 give a wrong answer or end the program on the tests below, and the proof refuses every one. 16 are proved and give the same answers: they change when values are looked at sixteen bytes at a time, how much room is taken for headers, or from which of two tables of the same length the length is taken. The other 256 give the same answers on the tests and are refused; most change what the table says of a byte that no test has.

## What was changed, and why

- **A reason with a byte that is not ASCII** is given like any other. The origin gives an empty reason there, since it gives text and the bytes need not be UTF-8; here the answer is a place.
- **A chunk's line has at least one digit** (RFC 9112 §7.1: `chunk-size = 1*HEXDIG`). The origin reads the line `\r\n`, and `;x\r\n`, as the size 0, which is the size that ends a body.
- **The number of headers** is a limit that is passed, not the length of an array of the caller.

`tests/cases.txt` has cases of the first two.

## What was left out

The settings that take what the standard does not allow (`ParserConfig`), and headers kept in memory of the caller.

## Speed

A program that reads one head 100,000 times, less what it takes to take the bytes in; nanoseconds a head, best of fifteen runs. The origin chooses vector instructions when it runs; here values are looked at sixteen bytes at a time, and the compiler makes of that what every processor of the family has.

| Head | origin | this package |
| --- | ---: | ---: |
| request, 68 bytes, 2 headers | 26 | 70 |
| request, 462 bytes, 8 headers | 65 | 200 |
| response, 75 bytes, 2 headers | 30 | 51 |
| response, 243 bytes, 6 headers | 44 | 79 |

## Tests

`gotgan test` builds `tests/driver.bmb` with the package and runs 2,447 cases: bytes, and where the parts stand in them, or `Part`, or the fault. `tests/reference.txt` has 2,442: the bytes of the origin's own tests, a head of each kind and a chunk's line cut short after every byte and with every byte replaced by fifteen others, seven to nine headers with room for eight, and 800 changes of the origin's texts at random. The expected output was computed by the origin crate (`tests/reference/`, a Cargo program depending on `httparse = "=1.10.1"`). `tests/cases.txt` has the five cases where the origin does otherwise.
