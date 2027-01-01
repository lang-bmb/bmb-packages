# Origin of the `httpbin` package

## Source

- Package: `httpbin` 0.10.4 (PyPI), "HTTP Request and Response Service", a program in Python with Flask.
- Repository: <https://github.com/psf/httpbin>. The published package does not say its commit.
- Files read: `httpbin/core.py`, `httpbin/helpers.py`.
- Licence of the origin: MIT or ISC. The text of the first is kept unchanged in [`LICENSE-MIT-origin`](LICENSE-MIT-origin). The port itself is under the repository's MIT licence.

## What it is

The program `httpbin` reads the requests of one connection on standard input and writes their answers on standard output, each as soon as its request is whole. A program that takes connections and starts another for each, such as `socat TCP-LISTEN:8080,fork,reuseaddr EXEC:./httpbin`, makes a server of it. It puts seven packages to work together: `http1` and `httparse` read the requests and write the answers, `mime`, `multer` and `form_urlencoded` take the forms apart, `cookie` the cookies, and `gzip` a body that came compressed.

| Path | Answer |
| --- | --- |
| `/get`, `/post`, `/put`, `/patch`, `/delete` | `args`, `headers`, `origin`, `url`; and with a body `data`, `files`, `form`, `json` |
| `/anything`, `/anything/..` | all of these and `method`, for any method |
| `/headers`, `/cookies`, `/ip`, `/user-agent` | that part alone |

Another path is a 404, another method a 405. A request that is not one of HTTP/1.1, or that does not say in one way where it ends, is a 400 (or a 501, when its form of transfer is not known), and the connection ends.

## What is proved

Every index, every sum and every call of the program is proved to be within its bounds, whatever the bytes are, so it does not stop on any request but for want of memory; and every loop ends. From the packages it has more: the requests are cut where every reader that keeps the contract of `http1` cuts them, and no header or body that a client sends can end a line of an answer. The body of every answer 200 is JSON (`told_in_json`, by the grammar of `std::json`): the package `json_writer` writes it, and its contracts carry that through every call, without reading the body again. What the JSON says has no contract: that is tested against the origin.

These functions have a contract without an `ensures`, since they only put together the parts of an answer, which nobody but the program itself reads: `httpbin::add`, `httpbin::address`, `httpbin::content`, `httpbin::cookies`, `httpbin::expects`, `httpbin::field`, `httpbin::fields`, `httpbin::form`, `httpbin::header`, `httpbin::headers`, `httpbin::pair`, `httpbin::part`, `httpbin::reason`, `httpbin::sealed`, `httpbin::shown`, `httpbin::text`, `httpbin::titled`, `httpbin::unpacked`, `httpbin_json::members`, `httpbin_json::order`.

**Proof cost** (the compiler of 2027-01-01, Z3 4.15.4): 44 definitions, 417 obligations, total rlimit 3,158,473, the largest single query 72,206.

## What was changed, and why

- `url` gives the target as it came. The origin shows some of the bytes that are written with `%` as the letters they stand for, and leaves out a `?` with nothing behind it.
- Two files with one name are a list, as fields are. The origin gives the first alone.
- Quotes around the value of a cookie are part of it (RFC 6265, section 4.1.1). The origin takes them away.
- The headers that proxies add are told like any other. The origin leaves them out unless `show_env` is asked for.
- A body with `Content-Encoding: gzip` is unpacked, up to 16 MiB. The origin tells the compressed bytes.
- `origin` is what X-Forwarded-For says, or empty: the program does not know the address of its client.
- JSON is written in UTF-8, not with `\u` for every letter that is not ASCII, and a number as it came. An error is a line of text, not a page.
- A client that sends `Expect: 100-continue` and waits is told to go on, as by the server that Flask brings.

There is no other difference: of 20,000 requests drawn at random (queries, forms, files, JSON, cookies), every answer 200 has the same bytes in its body as the origin's when that is told to write UTF-8, but for the first four of these.

## What was left out

The other paths of the origin (redirects, ways to sign in, delays, streams, pictures), and the methods HEAD and OPTIONS.

## Tests

`gotgan test` runs 146 cases: 133 requests drawn at random, whose code and body are what the origin answers, and 13 of the differences and of the ends. `tests/reference/compare.py` draws them and compares. `tests/reference/live.py` speaks to the program over pipes, and waits for every answer before it sends the next piece.
