# Comparing a port with its origin

`compare.py` asks two programs the same questions, drawn at random from a seed. `rust2bmb --reference` writes the two programs for what the origin's signatures settle (see [`../rust2bmb`](../rust2bmb)); the rest is added to them by hand.

```
python3 tools/reference/compare.py FUNCTIONS.json ORIGIN PORT [SEED [COUNT]]
python3 tools/reference/compare.py FUNCTIONS.json ORIGIN --store [SEED [COUNT]] > packages/NAME/tests/reference.txt
```

The first form prints for each function how many answers differ, and the shortest questions it can find that show it; it ends with 1 if any differ. The second writes what the origin answers in gotgan's case format `args|stdin|stdout`: every seed asked of every function of texts, then random questions.

Texts are made from the seeds of `FUNCTIONS.json` (the string literals of the origin's tests), cut, joined and changed in a few places, so that questions are near what the functions take. Numbers are near the bounds of their type and near powers of two.

## The form of questions and answers

A question is the name of a function and its arguments, each ended by a byte 31, and a byte 30 at the end. Numbers are decimal, a character is its number, a `bool` is `1` or `0`.

An answer is the number of its bytes in decimal, a line end, and the bytes. In it:

| Value | Written as |
| --- | --- |
| text, bytes | the number of bytes, a line end, the bytes |
| a number, a character | decimal, then `;` |
| `bool` | `T` or `F` |
| `Option` | `N`, or `S` and the value |
| `Result` | `E`, or `O` and the value; what the error is is not written |
| a list | `[`, the number of elements, `;`, the elements |
| `()` | nothing |
| an order (`Ordering`) | `-1;`, `0;` or `1;` |
| a value of the crate's own type | nothing: that there is one is the answer |
| no value could be made of an argument's text | `!` and nothing else |
| a panic of the origin | `P`; the port is then expected to stop too |

One run of a program answers all questions, so 20,000 take less than a second where the functions are quick.
