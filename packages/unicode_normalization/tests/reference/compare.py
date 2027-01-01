#!/usr/bin/env python3
"""Unicode's own tests (NormalizationTest.txt), every code point, and random texts for `tests/driver.bmb` and for the origin. The random texts are
of letters that the rules name: pairs that compose with marks between them, marks of every class, parts of Hangul syllables.

usage: compare.py NormalizationTest.txt TABLES.rs DRIVER REFERENCE SEED COUNT [--store]    TABLES.rs is what REFERENCE answers to `tables`
with --store the lines for ../cases.txt"""
import hashlib
import random
import re
import subprocess
import sys

FORMS = ("NFC", "NFD", "NFKC", "NFKD")


def ask(program, data):
    return subprocess.run([program], input=data.encode(), capture_output=True, check=True).stdout.decode()


def answers(program, texts):
    out = ask(program, "".join(t + "\x1e" for t in texts)).split("\x1f\n")
    assert len(out) == len(texts) + 1, (len(out), len(texts))
    return [o.split("\x1f") for o in out[:-1]]


def official(path):
    """(the part, the text, its four forms) as the file says them"""
    part, rows = 0, []
    for line in open(path, encoding="utf-8"):
        if line.startswith("@Part"):
            part = int(line[5])
        elif line[0] not in "#@\n":
            a, b, c, d, e = ("".join(chr(int(x, 16)) for x in f.split()) for f in line.split(";")[:5])
            rows += [(part, t, [b, c, d, e]) for t in (a, b, c)] + [(part, t, [d, e, d, e]) for t in (d, e)]
    return rows


def random_texts(tables, rng, count):
    t = dict(re.findall(r"const (\w+): .*? = &\[(.*?)\];", open(tables).read(), re.S))
    classes = {}
    for c, k in re.findall(r"\((\d+), \d+, (\d+)\)", t["CLASSES"]):
        classes.setdefault(int(k), []).append(int(c))
    pairs = [(int(k) >> 32, int(k) & 0xFFFFFFFF, int(c)) for k, c in re.findall(r"\((\d+), (\d+)\)", t["PAIRS"])]
    taken = [int(c) for c in re.findall(r"\((\d+), ", t["PARTS"])]

    def mark():
        return rng.choice(classes[rng.choice(sorted(classes))])

    def piece():
        k, (a, b, c) = rng.randrange(6), rng.choice(pairs)
        if k == 0:
            return [a] + [mark() for _ in range(rng.randrange(3))] + [b]
        if k == 1:
            return [c] + [mark() for _ in range(rng.randrange(4))] + [rng.choice(pairs)[1]]
        if k == 2:
            return [rng.randint(0x10FF, 0x1113), rng.randint(0x1160, 0x1176), rng.randint(0x11A6, 0x11C3)][:rng.randint(1, 3)]
        if k == 3:
            return [0xAC00 + 28 * rng.randrange(399) + rng.choice((0, 0, 5)), rng.randint(0x11A6, 0x11C3)]
        if k == 4:
            return [rng.choice(taken)] + [mark() for _ in range(rng.randrange(25))]
        return [rng.choice((0x41, 0x20, 0xFF, 0x4E00, 0xFFFD, 0x10FFFF)), mark()]

    return ["".join(map(chr, sum((piece() for _ in range(rng.randint(1, 4))), []))) for _ in range(count)]


def escape(s):
    return "".join({"\\": "\\\\", "|": "\\x7c"}.get(c, c if 32 <= ord(c) < 127 else "".join("\\x%02x" % b for b in c.encode())) for c in s)


def main():
    path, tables, driver, reference, seed, count = sys.argv[1:7]
    rows = official(path)
    everything = ask(reference, "all")
    if sys.argv[7:] == ["--store"]:
        print("# The SHA-256 of what the origin answers for every code point; then texts of Unicode's NormalizationTest-18.0.0.txt, 40 to a line, and their forms NFC, NFD, NFKC, NFKD as it says: parts 0 and 5, every 40th text of parts 2 and 4, every 10th of part 3")
        print("|sum|%s \\n" % " ".join(map(str, hashlib.sha256(everything.encode()).digest())))
        rows = [r for i, r in enumerate(rows) if i % {0: 1, 1: len(rows) + 1, 2: 40, 3: 10, 4: 40, 5: 1}[r[0]] == 0]
        for i in range(0, len(rows), 40):
            print("|%s|%s" % ("".join(escape(t) + "\\x1e" for _, t, _ in rows[i:i + 40]), "".join("".join(escape(f) + "\\x1f" for f in w) + "\\n" for _, _, w in rows[i:i + 40])))
        return
    bad = ask(driver, "all") != everything
    print("every code point:", "differs" if bad else "the same")
    texts = random_texts(tables, random.Random(int(seed)), int(count))
    for name, some, want in (("official", [r[1] for r in rows], [r[2] for r in rows]), ("random", texts, answers(reference, texts))):
        wrong = [(t, f, g, w) for t, got, wanted in zip(some, answers(driver, some), want, strict=True) for f, g, w in zip(FORMS, got, wanted, strict=True) if g != w]
        for t, f, g, w in wrong[:5]:
            print(name, f, ascii(t), "here:", ascii(g), "wanted:", ascii(w))
        print("%s: %d texts, %d answers that differ" % (name, len(some), len(wrong)))
        bad += len(wrong)
    sys.exit(bad > 0)


main()
