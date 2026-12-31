# Origin of the `http1` package

## Source

- Crate: `hyper` 1.13.1 (crates.io), "A protective and efficient HTTP library for all."
- Repository: <https://github.com/hyperium/hyper>, commit `16ac4b5f42b0933d95ae9782c635d5d4c7173afc` (from the crate's `.cargo_vcs_info.json`).
- Files read: `src/proto/h1/role.rs` (`Server::parse`), `src/proto/h1/decode.rs`, `src/headers.rs`.
- Licence of the origin: MIT. The text is kept unchanged in [`LICENSE-MIT-origin`](LICENSE-MIT-origin). The port itself is under the repository's MIT licence.

## What was ported

| Origin (Rust) | Port (BMB, `src/http1.bmb`) |
| --- | --- |
| `Server::parse`: the lines Content-Length and Transfer-Encoding | `length`, which gives a `Length` or a `Refusal` |
| `Decoder` for a body of a length and one in chunks | `body`, with the package `chunked_transfer` |
| `Server::parse`: `keep_alive`, `connection_has` | `stays` |
| `Server::encode`: the first line, the header lines and Content-Length | `answer` in `src/http1_write.bmb` |
| the head, which the origin reads with `httparse` | `read`, with the package `httparse`, which gives the whole message |

The origin is a server that waits for bytes and hands the body on as it comes. Here the caller keeps the bytes, and `read` says what they are: a whole message, the start of one, or why they are none. Who wants a long body as it comes calls `length`, and `chunked_transfer::feed` for one in chunks.

## Contracts

- `length` gives what the header lines say (`said`, a line at a time from the first) as a length or a refusal (`verdict`). Every line counts, not the first or the last.
- `read` gives a message only with the head that stands there, the body of the length that the head says, and the place where it ends (`is_got`). A refusal is one of the head that is given with it.
- **Bytes start with one message and no other** (`one_end`): two readers that keep this contract, with whatever limits for the number of header lines, cut the bytes at the same place. Requests are smuggled where two readers do not.
- **What follows a message does not change it** (`later`).
- `stays` says whether the connection stays open: `close` in the list of any line Connection ends it; else HTTP/1.1 keeps it, and HTTP/1.0 only where `keep-alive` asks for it (`asks`, `listed`, `item`).

- `answer` of the unit `http1_write` writes a response, or says that it cannot (`can_answer`): exactly when the code has not three digits, or the reason, a name or a value could not be read back from where it would stand, or a field says a length. The answer comes with the head that its bytes hold (`gives`): it is one that `httparse` reads (`is_response`), its headers are the fields in their order and then the length of the body, and the body follows it to the end. So no value can end its line and begin a header or a body of its own.

Every function has a contract with an `ensures`.

**Proof cost** (the compiler of 2026-12-31, Z3 4.15.4): 58 definitions, 600 obligations, total rlimit 6,734,652, the largest single query 500,747.

**What the proof refuses.** 221 programs were made from the reader's functions by one wrong edit each (a comparison or a condition changed, a number, an index or an operator changed). The proof refuses all 221. Built without the proof and run on the cases, 136 of them give other answers, 41 stop with a trap, and 44 answer as before.

## What was changed, and why

- **Both a Content-Length and a Transfer-Encoding is refused.** The origin takes the chunks, as RFC 9112 (section 6.3) allows, which also says that such a request ought to be handled as an error: a reader before this one may have taken the number.
- **`chunked` alone is the one form of transfer that is known.** The origin looks at the last form only and passes on a body of `gzip, chunked` without a word about the rest, and takes `chunked` twice as once, which RFC 9112 (section 6.1) forbids.
- **Trailer fields are not read**, as `chunked_transfer` says: such a body is broken. The origin reads them.
- A response has the fields that the caller gives, as it gives them, and no Date.
- A length of more than 18446744073709551613 is a length like any other, whose bytes have not all come. The origin refuses it at once, since it uses the last numbers for something else.
- A list in the line Connection is read byte by byte. The origin passes over a line with a byte that is not ASCII.

There is no other difference: of 200,000 connections drawn at random, each with one to three requests, some cut short, the server of the origin hands on the same requests, with the same bodies, and stops at the same one, except for those that hold one of the first four. `tests/cases.txt` has a case of each of these.

## What was left out

Reading responses, whose body may also end with the connection; `Expect: 100-continue`; and `Upgrade` and `CONNECT`, after which the bytes are no longer HTTP/1.1.

## Tests

`gotgan test` builds `tests/driver.bmb` with the package and runs 121 cases: a connection, and the requests that are read from it; and responses to write. `tests/reference.txt` has 100 drawn at random, whose expected output was computed by the server of the origin (`tests/reference/`, a Cargo project of its own).
