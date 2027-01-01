# Origin of the `jsonwebtoken` package

## Source

- Crate: `jsonwebtoken` 12.0.0 (crates.io), JSON Web Tokens for Rust.
- Repository: <https://github.com/Keats/jsonwebtoken>, commit `3b6f68fcd21311143bbeb83e78e3a6001cc15ae5` (from the crate's `.cargo_vcs_info.json`).
- Files read: `src/decoding.rs`, `encoding.rs`, `header.rs`, `validation.rs`, `serialization.rs`, `algorithms.rs`, `errors.rs`, `src/crypto/mod.rs`.
- Licence of the origin: MIT, whose text is kept unchanged in [`LICENSE-MIT-origin`](LICENSE-MIT-origin). The port itself is under the repository's MIT licence.

## What was ported

| Origin (Rust) | Port (BMB) |
| --- | --- |
| `b64_encode`, `b64_decode` | `jsonwebtoken_text::write`, `read` |
| `decode`, `verify_signature_body`, `Header::from_encoded` | `jsonwebtoken::open`: the claims as JSON, with the package `hmac` |
| `validate`: `exp`, `nbf` | `jsonwebtoken::date`, `judge`, with the time given by the caller |
| `validate`: `aud`, `iss`, `sub` | `jsonwebtoken::claims` |
| `encode` with the default header | `jsonwebtoken::sign`, `text` |

Only HS256 (HMAC with SHA-256) is known.

## Contracts

- **What is opened was signed** (`open`): when a token is opened, its third part is the HMAC-SHA256 of everything before the last dot under the key (`sealed`), its head names HS256 once and asks for nothing that has to be understood (`hs256`), and the head and the claims are the JSON texts that the first two parts stand for (`opened`).
- **Every refusal is true** (`faulty`): `Parts` has not two dots, `Text` has a part that is no base64, `Head` and `Claims` are no JSON, `Method` has a head that does not say HS256, `Signature` has a third part that is not the mac.
- One token has one text: letters whose left-over bits are not zero are refused (`well`).
- `date` says what time a claim gives, `judge` what the present time makes of two such (`judged`).
- `claims` is true of a claim that is the text, or a list with it, and only of one that reads so, with its escapes or without (`claimed`, `meant`).
- `sign` gives a token whose last part is the mac of the others and whose second part stands for the claims (`signed`); `text` joins it, and `parted` proves that `open` looks for the parts where they stand.
- A key is not empty: an empty one is refused where the program is compiled.

Every function has a contract with an `ensures`. That a token which was signed is opened again is not proved: a proof does not know that two slices with the same bytes have the same mac, and that the head which `sign` writes is JSON is left to the tests.

**Proof cost** (the compiler of 2027-01-01, Z3 4.15.4): 36 definitions, 304 obligations, total rlimit 5,579,893, the largest single query 500,796.

**What the proof refuses.** 207 programs were made from the functions by one wrong edit each (a comparison or a condition changed, a number, an index or an operator changed). The proof refuses 199. Seven of the others are the same program: they change how much room is asked for, a test that no node fails, or a length that is no multiple of four. One is not: `claims` may say no to a name that is written with escapes, since `std::json` does not promise to read one, and the edit makes it do so always; the tests refuse it. Built without the proof and run on the cases, 135 give other answers, 51 stop with a trap or for lack of room, and 21 answer as before (the seven among them).

## Differences from the origin

- The caller gives the time. The origin reads the clock.
- A token ends at `exp`, as RFC 7519 (section 4.1.4) says: it holds before that second and no longer in it. The origin takes it for one more second.
- A part of a second in `exp` or `nbf` does not count; the origin rounds. A number with an exponent is no time here.
- A time that is no time (a text, one that does not fit 64 bits with a sign) is always said (`Verdict::Bad`). A negative `exp` is over. The origin takes times up to 2^64 and calls a negative one a wrong form; a list it refuses as wrong JSON.
- `nbf` is always looked at where it stands. The origin does so when it is told to.
- A claim that is there twice is no time and is no one's name. The origin refuses the token when it is one of the five that it knows.
- A list for `aud` or `iss` may hold things that are no texts beside the one asked for.
- A head with `b64` is refused whatever it says, and so is one with `crit`; the origin takes `b64` when it is true. A head is refused when `alg` stands there twice or is written with an escape. The origin reads the escape and refuses the double.
- The other members of the head are not read: the origin refuses a head whose `typ` is no text.
- The mac is looked at before the claims are read. Both refuse the same tokens, but where a token has two faults the one that is named can be another.

There is no other difference: of 190,000 tokens drawn at random, opened or signed, the answer is the same but for those above.

## What was left out

The other algorithms (RSA, elliptic curves, SHA-384 and SHA-512), keys as PEM, DER and JWK, tokens whose claims are not read, and macs over contents that stand elsewhere.

## Tests

`gotgan test` builds `tests/driver.bmb` with the package and runs 158 cases: the tokens of RFC 7515 and jwt.io, every refusal, the times and the names. `tests/reference.txt` has 100 drawn at random, whose expected output was computed by the origin (`tests/reference/`, a Cargo project of its own).
