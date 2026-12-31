# Origin of the `cookie_store` package

## Source

- Crate: `cookie_store` 0.22.1 (crates.io), "Implementation of Cookie storage and retrieval".
- Repository: <https://github.com/pfernie/cookie_store>, commit `f29b1cf2cce8bd906ce4acec93d48dc9040b2b6d` (from the crate's `.cargo_vcs_info.json`).
- Files read: `src/cookie.rs`, `src/cookie_domain.rs`, `src/cookie_expiration.rs`, `src/cookie_path.rs`, `src/cookie_store.rs`, `src/utils.rs`.
- Licence of the origin: `MIT OR Apache-2.0`. The texts are kept unchanged in [`LICENSE-MIT-origin`](LICENSE-MIT-origin) and [`LICENSE-APACHE-origin`](LICENSE-APACHE-origin). The port itself is under the repository's MIT licence.
- The dates are written from RFC 6265, section 5.1.1, and not from a crate; the crate `rfc_6265` 0.1.1 is what they are compared with.

## What was ported

| Origin (Rust) | Port (BMB) |
| --- | --- |
| `Cookie::try_from_raw_cookie`, `CookieDomain`, `CookiePath`, `CookieExpiration` | `cookie_store::receive`, which gives a `Kept` or a `Refusal` |
| `Cookie::matches`, `CookieDomain::matches`, `CookiePath::matches` | `cookie_store::is_sent`, `fits_domain`, `fits_path` |
| `CookieStore::insert`, `StoreAction` | `cookie_store::put`, `Change` |
| `CookieStore::get_request_values` | `cookie_store::line`, the value of the Cookie header |
| the date of Expires | `cookie_store_date::read` |

The store is a `Vec<Kept>`, and the moment is given by the caller: nothing here asks for the time.

## Contracts

- `receive` keeps a cookie as section 5.3 says: its domain, its path, when it ends, and it gives nothing exactly when there is a reason for it, which it names: a name or a value that cannot be sent before `HttpOnly`, and that before the domain.
- `is_sent` is section 5.4: the domain, the path, `Secure`, `HttpOnly` and the end, each as a predicate of its own.
- `put` says what the store is after it: the cookie at its end, in the place of the one with the same name, domain and path, or not in it; every other cookie stays. Where a cookie is barred, the place it names is that of the first one with the same name, domain and path. **A store in which no cookie stands twice stays so** (`stays_single`).
- `line` is proved by reading: **with `cookie::next`, piece by piece, the line gives the name and the value of each cookie that goes with the request, in the order of the store, and nothing else** (`chain`). Between two of them stand `;` and one space, and no other byte is written (`link`). It asks that every cookie of the store can be sent, which `receive` gives (`taken_sendable`) and `put` keeps (`stays_sendable`).
- `cookie_store_date::read` gives the seconds since 1970 when the text says a date by the rules of section 5.1.1, and else nothing.

Every function has a contract with an `ensures`.

**Proof cost** (the compiler of 2026-12-31, Z3 4.15.4): 99 functions and lemmas in the two units, 892 obligations, total rlimit 21,555,787, the largest single query 504,458.

**Wrong versions.** 599 versions with one change each were tried. The proof refuses 596, among them every one whose output on 20,000 stories differs. The three that are proved behave the same: a boundary that both sides treat alike, and one that is not reached.

## What was changed, and why

- **A cookie with a control character is not taken** (`Refusal::Text`). The origin takes it and writes it into the line of the next request.
- A void cookie takes away the one that was there. The origin keeps that one, marked as void, and says of the next one that it replaced it (`UpdatedExisting`) where the port says `Added`. What is sent is the same.
- The line has the cookies in the order in which they were first kept. The origin gives them in no fixed order. Section 5.4 advises to send longer paths first, which neither does.
- Whether the way is safe is told by the caller (`Place::safe`). The origin takes `localhost` and a loopback address for safe as well.
- The host is given in small letters, and one that is not ASCII in its written form (`xn--`). The origin does this through the crate `idna`.
- The last label of an address is a number, or the host stands in brackets. The origin asks the crate `url`.

There is no other difference: 300,000 stories drawn at random, each a new store with 2 to 8 answers and requests of several hosts, and then three requests more, are the same event by event.

## What was left out

The list of public suffixes (the origin's feature `public_suffix`): **without it a cookie for `com` is taken when the host is `com` or below it**, so a client of many sites has to ask such a list first. Also left out: saving and loading a store, and going over it by domain.

## Speed

A whole program that does each thing many times; nanoseconds for each, best of 9 runs.

| Work | Origin | Port |
| --- | ---: | ---: |
| read eight Set-Cookie lines into an empty store | 5743 | 3563 |
| the Cookie line of a request, from that store | 966 | 214 |

The origin asks for the time with each request; the port is given it.

## Tests

`gotgan test` builds `tests/driver.bmb` with the package and runs 100 cases of 6 stories each, drawn at random. The expected output was computed by the origin crate and by `rfc_6265` 0.1.1 (`tests/reference/`, a Cargo program depending on `cookie_store = "=0.22.1"`, `cookie = "=0.18.4"` and `rfc_6265 = "=0.1.1"`).
