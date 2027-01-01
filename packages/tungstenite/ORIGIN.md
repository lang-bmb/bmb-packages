# Origin of the `tungstenite` package

## Source

- Crate: `tungstenite` 0.30.0 (crates.io), WebSocket for Rust.
- Repository: <https://github.com/snapview/tungstenite-rs>, commit `7f4aeaf0944992c5664c8fb8e0d54577c7e18020` (from the crate's `.cargo_vcs_info.json`).
- Files read: `src/protocol/frame/frame.rs`, `mod.rs` and `coding.rs`, `src/protocol/mod.rs`, `src/protocol/message.rs`, `src/handshake/mod.rs`, `server.rs` and `client.rs`.
- Licence of the origin: MIT or Apache-2.0; it is used under MIT, whose text is kept unchanged in [`LICENSE-MIT-origin`](LICENSE-MIT-origin). The port itself is under the repository's MIT licence.

## What was ported

| Origin (Rust) | Port (BMB) |
| --- | --- |
| `FrameHeader::parse`, `FrameCodec::read_frame` | `tungstenite::read`: the frame at a place of the bytes, in place |
| `Frame::format`, `apply_mask` | `tungstenite::write`, `tungstenite::open` |
| `WebSocketContext::read_message_frame`, `IncompleteMessage` | `tungstenite_talk::hear`: takes one frame; a `Talk` holds the message that is open |
| `Frame::into_close`, `CloseCode::is_allowed` | `tungstenite_talk::closing`, `allowed` |
| `derive_accept_key` | `tungstenite_shake::sign`, with the package `sha1` |
| `create_response`, `VerifyData::verify_response` | `tungstenite_shake::ask` and `agreed`, for a head that `httparse` read |

## Contracts

- `read` says what stands at the place (`seen`): which bytes are a frame, where its payload lies, which are the beginning of one, and why others are none.
- **What is written is read** (`write`): at the place where a frame was written `seen` has that frame, with the same kind, end, mask and length, and its payload without the mask is what was given (`bares`). It stays so when more bytes follow (`stays`) and when longer payloads are allowed (`roomier`).
- `hear` says what a frame means for a server or a client whose message is open (`meant`), and what the message is then: a piece goes behind the bytes that were there, and nothing else touches them (`gathers`). A message of text that has ended is UTF-8. A frame that is refused, or is about the connection, leaves the message as it was; only a text that turns out not to be UTF-8 has been put in.
- `ask` and `agreed` say which heads open a connection (`asked`, `agreement`), and `sign` that the key of the answer is the base64 text of the SHA-1 digest of the key with the fixed text behind it (`signed`).

Every function has a contract with an `ensures`.

**Proof cost** (the compiler of 2027-01-01, Z3 4.15.4): 36 definitions, 337 obligations, total rlimit 7,679,203, the largest single query 501,563.

**What the proof refuses.** 376 programs were made from the functions by one wrong edit each (a comparison or a condition changed, a number, an index or an operator changed). The proof refuses 372. The other four are the same program: two change a bound no first byte of a control frame is near, one the mask that stands for none, one a number that names a kind inside a function. Built without the proof and run on the cases, 227 give other answers, 108 stop with a trap, and 41 answer as before (the four among them).

## What was changed, and why

- **A length is written in the shortest way**, as RFC 6455 (section 5.2) demands. The origin takes longer ways too, and a length of 2^63 or more. So a frame has one reading, and a Close, Ping or Pong whose length is written in more than one byte is refused.
- A frame that can only be wrong is refused after its first two bytes. The origin waits for its whole head, and for some reasons its payload.
- Text is found not to be UTF-8 when the message ends. The origin finds it with the piece that holds the wrong byte, and so before a Ping that comes behind that piece.
- A Close with a number that none may have is given as it came, and `allowed` tells. The origin gives the number 1002 and words of its own instead.
- The Connection of an answer may list `upgrade` with other words, as that of a request. The origin takes `Upgrade` alone.
- An answer with Sec-WebSocket-Extensions is refused, since the request asked for none (RFC 6455, section 4.1). The origin has this as a thing to do.
- When a header line stands twice, the first counts, as in the origin. Every Connection counts, where the origin reads the first.

There is no other difference: for 200,000 lines drawn at random (bytes that came, frames to write, keys, requests, answers) both say the same but for those that hold one of the forms above.

## What was left out

The connection itself and its buffers, the order of closing it (who sends the Close back, and when the connection ends), drawing a mask, and protocols and extensions agreed on in the handshake.

## Tests

`gotgan test` builds `tests/driver.bmb` with the package and runs 161 cases. `tests/reference.txt` has 115 lines drawn at random with the answers of the origin (`tests/reference/`, a Cargo project of its own).
