# Origin of the `punycode` package

## Source

- Crate: `idna` 1.1.0, the module `punycode`.
- Repository: <https://github.com/servo/rust-url>, directory `idna`, commit `91377f48bf35011d042aa5abef9e7f2a0a625aaa`.
- Files read: `src/punycode.rs`, `tests/punycode.rs`, `tests/punycode_tests.json` (the samples of RFC 3492, section 7.1, and others).
- Licence of the origin: MIT OR Apache-2.0; the MIT text is kept unchanged in [`LICENSE-MIT-origin`](LICENSE-MIT-origin). The port itself is under the repository's MIT licence.

## What was ported

| Origin | Port |
| --- | --- |
| `decode`, `Decoder::decode` | `decode` |
| `decode_to_string` | `decode_to_string` |
| `encode`, `encode_into` | `encode` |
| `encode_str` | `encode_str` |
| `adapt`, `value_to_digit` | `adapt`, `letter` |

Not ported: the variant for callers inside the crate, which leaves out checks, and the rest of `idna` (the tables of UTS 46).

## Contracts

- **`decode(s)`** gives the text that RFC 3492 says, and says when there is none. The state of reading after `m` characters were put in is defined as in the standard (`stand`: where the next number begins, the place and the number of the last character, the bias), and so is the character at each place (`told`). `Ok(v)`: every number is one that ends, comes to less than 2^32 and gives a character (`right`), nothing is left over, and `v` has those characters (`reads`). `Err(m)`: `m` characters were put in and the next number is none of those, or one of the plain characters in front is not ASCII (`refused`).
- **`encode(v)`**: what it gives reads back to `v` (`reads`). It is made by code that promises nothing and read again before it is given. `None` promises nothing: it is given when a number comes to 2^32 or more, which needs a text of thousands of characters. No text has been found for which the reading back fails.

**Not proved:** `decode_to_string` and `encode_str` only change the form of what the two above give or take, and `written`, `write_number` and `letter` are checked by the reading back. They have a contract without an `ensures` for that reason: `punycode::decode_to_string`, `punycode::encode_str`, `punycode::letter`, `punycode::write_number`, `punycode::written`.

**Proof cost** (the compiler of 2027-01-01, Z3 4.15.4): 28 definitions, 318 obligations, total rlimit 10,199,756, the largest single query 501,000.

## What was changed, and why

- **Errors say where**: `decode` gives the number of characters put in before the place that is wrong. The origin gives `None`.
- **Characters are put in their place at once**, where the origin keeps the places and sorts them at the end. Both move what is behind each new character.

**What the proof refuses.** Of 40 programs made by one wrong edit each, drawn at random, the proof refuses 29. Of the 11 left, 3 give the same answers and the stored cases find 8, all in the writing, which is only read back: it then gives `None` where there is an answer.

## Speed

Seconds for all, least of three runs, both asked through the same form of questions:

| | origin | this package |
| --- | --- | --- |
| 100,000 labels written | 0.132 | 0.169 |
| the same read | 0.148 | 0.172 |
| 20 texts of 3,000 characters written | 0.009 | 0.006 |
| the same read | 0.057 | 0.009 |

Writing includes the reading back.

## Tests

`tests/driver.bmb` and `tests/reference/` were written by `rust2bmb --reference` from the origin's signatures; by hand the two arms of a `match` were changed, because `decode_to_string` gives a `Result` here, and the texts of `punycode_tests.json` were taken as seeds. `tests/reference.txt` holds 600 questions and the origin's answers (`tools/reference/compare.py --store`), all the origin's samples in both directions among them.

Beyond the stored cases, 260,000 questions drawn at random were given to both programs, 162,605 of them answered with a value; no answer differed. Nor did it for 348 texts of up to 5,000 characters, made to come near the limit of 2^32, and for what was written of them.
