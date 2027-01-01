# Origin of the `tungstenite_echo` package

## Source

- Program: `examples/autobahn-server.rs` of the crate `tungstenite` 0.30.0 (crates.io), a server that sends every message back, which the test suite Autobahn is run against.
- Repository: <https://github.com/snapview/tungstenite-rs>, commit `7f4aeaf0944992c5664c8fb8e0d54577c7e18020`.
- Files read besides: `src/protocol/mod.rs` (what is answered to a Ping and to a Close).
- Licence of the origin: MIT or Apache-2.0; the MIT text is kept unchanged in [`LICENSE-MIT-origin`](LICENSE-MIT-origin). The port itself is under the repository's MIT licence.

## What it is

The program `echo` is the server's side of one connection on standard input and output. It opens the connection, sends each message back as soon as its last frame is whole, answers a Ping with its Pong and a Close with the same Close, and ends. A program that takes connections and starts another for each, such as `socat TCP-LISTEN:3012,fork,reuseaddr EXEC:./echo`, makes a server of it.

It is made of two packages, `tungstenite` and `http1`, and it is the first that needs `std::io::read` and `std::io::flush`: a client waits for an answer before it sends more.

## Contracts

- **A message goes back with the bytes it came with** (`tungstenite_echo::hear`, `answered`): when what was heard is the end of a message, what is written behind the bytes that stood there is one frame, whole, without a mask, of the same kind, and it holds the message (`written`). What was heard, and which bytes the message has, is what the package `tungstenite` says of them.
- `hear` and `shake` say a place behind the one they were given and within the bytes, so the program comes to an end of what has come. A message has at most 64 MiB.

That a Ping gets its Pong, a Close its Close, and a wrong frame the right number has no contract but that nothing is taken away; the tests ask for them.

**Proof cost** (the compiler of 2027-01-01, Z3 4.15.4): 12 definitions, 83 obligations, total rlimit 512,015, the largest single query 51,955.

**What the proof refuses.** Of the 43 programs that one wrong edit makes of `tungstenite_echo`, the proof refuses 13 and the tests 22 others that answer wrongly; 8 answer nothing differently. So the contract keeps what comes back, and the numbers and words around it are the tests'.

## Differences from the origin

- A frame that ends the connection is answered with a Close that says why: 1002, 1007 for text that is not UTF-8, 1009 for a message that is too long. The origin ends without a word.
- A Close with a number that none may have is answered with 1002 alone. The origin adds the words `Protocol violation`.
- The differences of the package `tungstenite` are this program's too: a length that is written too long is refused, a frame that can only be wrong is refused after its first two bytes, and text is found not to be UTF-8 when its message ends.
- A request that does not open a connection is answered with a 400. The origin ends without an answer.

There is no other difference: of 90,000 streams of frames drawn at random, every one is answered with the bytes that the origin sends, but for these.

## Tests

`gotgan test` runs 45 cases: 30 streams of frames and 15 requests. `tests/reference/compare.py` draws streams and compares with the origin (a Cargo project of its own). `tests/reference/live.py` speaks to the program over pipes: it waits for every answer before it sends the next piece, sends a message of 3 MB, and one byte after another.
