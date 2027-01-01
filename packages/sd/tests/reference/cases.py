#!/usr/bin/env python3
"""Writes reference.txt: what sd 1.0.0 (Rust) writes for the cases of its own tests and for cases drawn at random.

usage: cases.py SD > ../reference.txt
       cases.py SD PORT SEED COUNT    compares the two programs on COUNT cases drawn at random
"""
import random
import subprocess
import sys

BITS = ["a", "b", "ab", "foo", "Foo", "x", "1", "22", " ", "\n", ".", "$", "-", "_", "\t", "/", "("]
WIDE = ["é", "한", "😀"]
FIND = ["a", "b+", "a*", "^a", "b$", "\\d+", "(a)(b)?", "(?P<n>fo+)", "[ab]+", "x|1", "", ".", ".*", "\\s", "$", "^", "\\bfoo\\b", "(a|ab)(b*)", "[^a]", "\\n", "(x", "a{2}", "o", "b+?", "a.b", "^.", "(?i)FOO", "\\."]
WITH = ["", "X", "$0", "$1", "${1}a", "$n", "${n}-$2", "\\n", "\\t$1", "$$", "$1a", "$9", "$", "a$", "\\x41", "\\u00e9", "\\q", "\\061", "\\0", "${", "<$0>", "\\\\", "é", "$1$2", "\\", "$1-a", "${1a}", "$0a", "$ 1a", "\\x4a", "\\x4A|", "\\xe", "\\u0041", "\\u00E9!", "\\u004", "\\ud800", "\\101b", "\\75", "\\475", "\\400", "\\b\\f\\r\\'\\\""]
FLAGS = ["", "c", "i", "m", "e", "s", "w", "is", "ms", "iw", "wi", "se", "z", "sm", "ism", "sc", "ew"]
OWN = [
    (["abc\\d+", ""], "abc123def"),
    (["a\\dc", ""], "a7c"),
    (["--fixed-strings", "foo", "inner_before $1fine inner_after"], "outer_before foo outer_after"),
    (["find", "before $1bad after"], "stdin"),
    (["find", "\r\n\t$1bad\r"], "stdin"),
    (["find", "😈$1bad😇"], "stdin"),
    (["find", "$1Call $2($5, GetFM20ReturnKey(), $6)"], "stdin"),
    (["-n", "1", "foo", "bar"], "foo\nfoo\nfoo"),
    (["--preview", "-n", "1", "foo", "bar"], "foo\nfoo\nfoo"),
    (["^b", "x"], "a\nb"),
    (["-f", "s", "^b|a.", "x"], "b\na\nb"),
    (["-f", "ms", "^b|a.", "x"], "b\na\nb"),
    (["-f", "sm", "^b|a.", "x"], "b\na\nb"),
    (["-f", "c", "a", "x"], "aA"),
    (["-f", "ic", "a", "x"], "aA"),
    (["--string-mode", "a.", "x"], "ab a."),
    (["-s", "a.", "x"], "ab a."),
    (["--flags", "i", "--max-replacements", "2", "A", "x"], "aaa"),
    *((["(a)", w], "cab") for w in ("$0a", "${1a}", "$ 1a", "\\x4a", "\\x4A|", "\\xe", "\\u0041", "\\u00E9!", "\\u004", "\\ud800", "\\101b", "\\75", "\\475", "\\400", "\\b\\f\\r\\'\\\"")),
    (["a"], "a"),
    (["-x", "a", "b"], "a"),
    (["-n", "x", "a", "b"], "a"),
]


def drawn(r):
    """Characters past ASCII stand only in texts, and only with patterns that can not split one (ORIGIN.md)."""
    a = ["-F"] if r.random() < 0.3 else []
    if r.random() < 0.3:
        a += ["-n", str(r.randrange(4))]
    if r.random() < 0.5:
        a += ["-f", r.choice(FLAGS)]
    find = r.choice(FIND) if r.random() < 0.9 else "".join(r.choice(BITS) for _ in range(r.randrange(3)))
    whole = find in ("a", "b+", "\\d+", "x|1", "[ab]+", "foo", "o", "(a)(b)?", "\\.")
    bits = BITS + WIDE if whole and "w" not in "".join(a) else BITS
    return a + ["--", find, r.choice(WITH)], "".join(r.choice(bits) for _ in range(r.randrange(16)))


def run(sd, args, text):
    p = subprocess.run([sd] + args, input=text.encode(), capture_output=True)
    return p.stdout if p.returncode == 0 else b"!"


def escaped(b):
    out = ""
    for c in b:
        ch = chr(c)
        if ch == "\\":
            out += "\\\\"
        elif ch == "\n":
            out += "\\n"
        elif 32 <= c < 127 and ch not in "|#":
            out += ch
        else:
            out += "\\x%02x" % c
    return out


def main():
    if len(sys.argv) > 2:
        r, bad, fine = random.Random(int(sys.argv[3])), 0, 0
        for _ in range(int(sys.argv[4])):
            args, text = drawn(r)
            x, y = run(sys.argv[1], args, text), run(sys.argv[2], args, text)
            fine += x != b"!"
            if x != y:
                bad += 1
                print(args, repr(text), x, y)
        print("%s cases, %d of them answered, %d different" % (sys.argv[4], fine, bad))
        sys.exit(1 if bad else 0)
    r = random.Random(20270101)
    print("# Written by tests/reference/cases.py: the arguments, each with a byte 31 behind it, a byte 30 and a text | what sd 1.0.0 writes, and `!` where it refuses")
    for args, text in OWN + [drawn(r) for _ in range(600)]:
        t = "".join(a + "\x1f" for a in args) + "\x1e" + text
        print("|%s|%s" % (escaped(t.encode()), escaped(run(sys.argv[1], args, text))))


main()
