# Origin of the `html_escape` package

## Source

- Crate: `html-escape` 0.3.1 (Rust), "encoding and decoding HTML text".
- Repository: <https://github.com/magiclen/html-escape>, read as published on crates.io.
- Files read: `src/encode/html_entity/`, `src/decode/html_entity/mod.rs`, `src/lib.rs`.
- How a browser reads references, and their names, are those of the [HTML standard](https://html.spec.whatwg.org/multipage/parsing.html#character-reference-state), with its table [`entities.json`](https://html.spec.whatwg.org/entities.json) of 2,231 names as it stood on 2027-01-01.
- Licence of the origin: MIT, kept unchanged in [`LICENSE-MIT-origin`](LICENSE-MIT-origin). The port itself is under the repository's MIT licence.

## What was ported

| Origin (Rust) | Port (BMB) |
| --- | --- |
| `encode_text_minimal`, `encode_text` | `html_escape::encode(x, &Place::Minimal)`, `Place::Text` |
| `encode_double_quoted_attribute`, `encode_single_quoted_attribute`, `encode_quoted_attribute` | `Place::Double`, `Place::Single`, `Place::Quoted` |
| `encode_safe`, `encode_unquoted_attribute` | `Place::Safe`, `Place::Unquoted` |
| `decode_html_entities` | `html_escape::decode(t, &Manner::Exact)` |
| not in the origin | `Manner::Text` and `Manner::Attribute`: references as browsers read them, where `&copy` needs no semicolon, 128 is the euro sign, and a number that is no character is U+FFFD |

`encode_bytes` and `decode_bytes` are the same on bytes. Left out: the forms that write to a `Vec` or a writer that the caller has, and the escapes inside `<script>` and `<style>`.

The names are `src/html_escape_names.bmb`, which [`rust2bmb --tables`](../../tools/rust2bmb) writes from the standard's file by way of `tests/reference/table.py`.

## Contracts

- **`encode_bytes(x, p)`**: the answer is exactly the bytes of x one after another, each as it is or, where the place cannot hold it (`is_marked`), as `&amp;`, `&lt;`, `&gt;`, `&quot;` or `&#x..;`.
- **`decode_bytes(t, m)`**: as long as t has only references that `encode` writes, the answer is what those say, one byte for each.
- **`round_trip`**, proved and never run: what `encode_bytes` gives for any x, `decode_bytes` reads back as x, for every place and in every manner. It asks that x has no control that the place would write as a number, since those are refused when read; only `Unquoted` writes such.
- **`html_escape_names::find(s, a, b)`**: a row that it gives has exactly the bytes a..b of s as its name.

Without a contract that says what they answer are `named` and `number`, which read the references that `encode` does not write: proved is only that they stay in the text. `meant` and `is_exact`, and `encode`, `decode` and `text`, which only turn the bytes above into a `String`, have no contract. These are compared, see below.

**Proof cost** (the compiler of 2027-01-01, Z3 4.15.4): 35 definitions, 329 obligations, total rlimit 66,140,312, the largest single query 1,687,835. Most of it is the table: every obligation that opens one of its four arrays carries all of their elements.

**What the proof refuses.** Of 30 programs made by one wrong edit each in `html_escape`, the proof refuses 22 and the cases find 7 more; the last gives the same answers.

## Speed

400,000 texts of about 100 bytes, half of them written and half read, one machine, user seconds: 0.54 here, 0.34 with the origin, which copies the stretches between references whole where the port goes byte by byte.

## Tests

`gotgan test` asks for every name of the table, alone and in the middle of letters, in each manner, and 1,500 texts put together from names, parts of names, numbers and signs.

`tests/reference/compare.py` asks others the same for 300,000 texts and for every name: the origin for every place and for `Exact`, and for the two manners of a browser the JavaScript module `entities` 9.0.1. No answer differs, and everything written is read back in all three manners.
