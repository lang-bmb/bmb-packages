# Origin of the `ureq_proto` package

## Source

- Crate: `ureq-proto` 0.7.3 (crates.io), the protocol of the HTTP client `ureq` without its connections.
- Repository: <https://github.com/algesten/ureq-proto>, commit `7656914be3322a25e77796960ff1062db57f97b9` (from the crate's `.cargo_vcs_info.json`).
- Files read: `src/client/redirect.rs`, `src/client/amended.rs`, `src/client/mod.rs`, `src/ext.rs`.
- Licence of the origin: MIT or Apache-2.0; it is used under MIT, whose text is kept unchanged in [`LICENSE-MIT-origin`](LICENSE-MIT-origin). The port itself is under the repository's MIT licence.

## What was ported

| Origin (Rust) | Port (BMB, `src/ureq_proto.bmb`) |
| --- | --- |
| `Call<Redirect>::as_new_call` | `follow`: the next request, that none is sent, or that the place cannot be read |
| `RedirectAuthHeaders` | the argument `keep` |
| `join`, `join_path` of `amended.rs` | `fluent_uri_resolve::resolve` |
| `encode_location` | `mend` |
| the head that `Call<SendRequest>::write` writes for a request without a body | `write`, with `http1_ask::ask` |

A client asks `http1_reply::read` for the response, takes its field Location, and gives it to `follow`; `write` gives the bytes of the next request.

## Contracts

- **A secret goes nowhere else** (`no_leak`). When a field Authorization stands in the next request, the caller allowed it, and the new address has the host and the port of the old one and goes the same way or by https (`trusted`). A field Cookie never goes on: the caller asks the jar again for the new address.
- `follow` says what the next request is made of (`follows`): the method (`turns`), the address that the place has against the old one (`fluent_uri_resolve::resolved`), and exactly the fields that may go on, in their order, with the bytes that they had (`passed`, `stays`). The fields about a body go when the method changes, and Host goes when the host or the port does.
- `mend` gives the place without its fragment, with the bytes that servers write though no address has them (a blank, `"`, `<`, `>`, a back quote, letters that are not ASCII) as `%` and two digits, a blank of the query as `+`, and every other byte as it is.
- `write` gives bytes that are read back as the method, the path and the query of the address, and the fields, behind a field Host when none was there (`aimed`, `headed`, `http1_ask::gives_bare`); when they cannot be written, it gives the target and the fields that are refused, and the contract says that they are.

Every function has a contract with an `ensures`.

**Proof cost** (the compiler of 2027-01-01, Z3 4.15.4): 32 definitions, 245 obligations, total rlimit 2,133,266, the largest single query 77,280.

**What the proof refuses.** 172 programs were made from the functions by one wrong edit each (a comparison or a condition changed, a number, an index or an operator changed). The proof refuses all 172. Built without the proof and run on the cases, 136 of them give other answers, 24 stop with a trap, and 12 answer as before.

## What was changed, and why

- **Another port is another place.** The origin compares the names of the hosts alone, so credentials for `http://a.example/` go on to `http://a.example:81/`, which may be another's server. Here they do not, and neither does the field Host.
- The credentials written in an address (`http://user:word@host/`) are not made into a field Authorization. The origin does this, for the address of a redirect too. The bytes stay in the address for a caller who wants them.
- The letters of a host are the same great or small, also when credentials are kept. The origin compares them as they are written there, and drops more.
- A place that is a fragment alone leads to the same address, as RFC 3986 (section 5.2.2) says. The origin, like `curl`, goes to its directory.
- Bytes that no address has, other than those above, and a `%` without two digits after it make a place that cannot be read. The origin sends `\`, `|`, `{`, `}`, `[`, `]` and `^` on as they are. It refuses a `%` in the name of a host, which RFC 3986 allows.
- The segments `.` and `..` of the old address are taken away too when a place is read against it, as `fluent_uri` does. The origin leaves them.
- The scheme stays as it is written, and so does an empty path in the address; the request has `/` for it. Host has the port that the address says, also when it is 80 or 443. The origin writes the scheme small and leaves these ports out.
- No request with CONNECT is written, since what it asks for is no path. The origin writes one, whose target lacks the port that RFC 9112 (section 3.2.3) asks for where the address says none.
- The name Host is written with a great letter, and the other names as the caller gave them. The origin writes them small.

There is no other difference: of 200,000 redirects drawn at random the next request, or that there is none, is the same but for those that hold one of the forms above. `tests/cases.txt` has a case of each of these.

## What was left out

The states of a call around this step (writing and reading bodies, waiting for `100 Continue`, when a connection is given back), and the server.

## Tests

`gotgan test` builds `tests/driver.bmb` with the package and runs 127 cases: the old request, the code and the place, and the address and the bytes of the next request. `tests/reference.txt` has 100 drawn at random, whose expected output was computed by the origin (`tests/reference/`, a Cargo project of its own).
