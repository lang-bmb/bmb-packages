#!/usr/bin/env python3
"""Headings put together from words and signs, the one and the other more than once in a text, asked of `tests/driver.bmb` and of comrak; then
each character of Unicode by itself and in a word.

usage: compare.py DRIVER REFERENCE UnicodeData.txt SEED COUNT
       compare.py DRIVER --store    the lines for ../cases.txt"""
import random
import subprocess
import sys

WORDS = [
    "a", "A", "b", "Foo", "foo", "foo-1", "1", "-", "--", " ", " ", "  ", "_", ".", "'", "(x)", "C++", "한글", "é", "É", "ΟΔΥΣΣΕΥΣ", "ΑΣ", "Σ", "Σ.",
    "İ", "ß", "ẞ", "Ǆ", "\u0301", "²", "½", "Ⅷ", "€", "🎉", "\t", "‿", "ა", "Ა", "\u200d", "中", "ᾼ", "ʰ", ":", "·",
]


def ask(program, texts):
    data = b"".join("".join(t + "\n" for t in x).encode() + b"\xff" for x in texts)
    return subprocess.run([program], input=data, stdout=subprocess.PIPE, check=True).stdout.decode().split("\n\n")[:-1]


def drawn(rng, count):
    return [["".join(rng.choice(WORDS) for _ in range(rng.randint(0, 3))) for _ in range(rng.randint(1, 9))] for _ in range(count)]


def escaped(data):
    return "".join(chr(b) if 32 <= b < 127 and b not in (92, 124) else {92: "\\\\", 10: "\\n"}.get(b, f"\\x{b:02x}") for b in data)


def store(driver):
    print("# Headings, \\xff behind the last of a text | their anchors, which are those of comrak 1.5.0")
    texts = [["Foo", "foo", "Foo-1", "foo 1", "FOO", "foo"], ["", "", "-1"], *drawn(random.Random(1), 400)]
    for i in range(0, len(texts), 50):
        data = b"".join("".join(t + "\n" for t in x).encode() + b"\xff" for x in texts[i:i + 50])
        print(f"|{escaped(data)}|{escaped(subprocess.run([driver], input=data, stdout=subprocess.PIPE, check=True).stdout)}")


def main():
    if sys.argv[2:] == ["--store"]:
        return store(sys.argv[1])
    rng = random.Random(int(sys.argv[4]))
    texts = drawn(rng, int(sys.argv[5]))
    # Characters of Unicode 16.0; comrak knows some that came after it.
    every = [chr(int(x.split(";")[0], 16)) for x in open(sys.argv[3], encoding="ascii")]
    every = [x for x in every if x >= " " and not "\ud800" <= x <= "\udfff"]
    texts += [[x] for x in every] + [["a" + x + "b"] for x in every]
    mine, other = (ask(x, texts) for x in sys.argv[1:3])
    wrong = [ascii(t) for t, x, y in zip(texts, mine, other, strict=True) if x != y]
    print(f"{len(wrong)} of {len(texts)} differ: {wrong[:12]}")
    sys.exit(bool(wrong))


main()
