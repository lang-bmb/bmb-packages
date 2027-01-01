#!/usr/bin/env python3
"""Texts for `tests/driver.bmb` and for others: every name of the standard's table in each manner, then random ones put together from names, parts of
names, numbers and signs. Writing and the exact reading are asked of the origin (src/main.rs), reading as a browser does of the module
`entities` (node.mjs); and what is written must read back.

usage: compare.py entities.json DRIVER REFERENCE ENTITIES_DIR SEED COUNT
       compare.py entities.json DRIVER --store    the lines for ../cases.txt"""
import json
import os
import random
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
SIGNS = ["&", "&", "&", ";", ";", "#", "x", "X", "=", " ", "<", ">", '"', "'", "/", "\\", "\n", "\t", "\r", "a", "Z", "0", "é", "한", "😀", "\x01", "\x7f", "`", "+", "-"]
NUMBERS = [0, 1, 9, 10, 12, 13, 31, 32, 38, 60, 65, 127, 128, 129, 130, 141, 150, 159, 160, 255, 0x7FF, 0x800, 0xD7FF, 0xD800, 0xDFFF, 0xE000, 0xFFFE, 0xFFFF, 0x10000, 0x10FFFF, 0x110000, 2**32 - 1, 2**32, 2**32 + 65, 2**64 + 65, 10**30]


def ask(command, texts):
    data = b"".join(t.encode() + b"\xff" for t in texts)
    return subprocess.run(command, input=data, stdout=subprocess.PIPE, check=True).stdout.decode().split("\n")[:-1]


def every(names):
    for n in names:
        for m in "ETA":
            yield m + "&" + n
            yield m + "&" + n.rstrip(";") + "q;=&" + n + "1"


def drawn(names, rng, count):
    def piece():
        k = rng.randrange(6)
        if k == 0:
            return "&" + rng.choice(names)
        if k == 1:
            n = rng.choice(names)
            return "&" + n[:rng.randint(1, len(n))] + rng.choice(["", "", ";", "=", "a"])
        if k == 2:
            v = rng.choice(NUMBERS)
            return rng.choice(["&#%d", "&#x%x", "&#X%X", "&#x0%X", "&#00%d"]) % v + rng.choice(["", ";", ";", ";", "g", "1"])
        if k == 3:
            return rng.choice(["&amp", "&lt", "&gt;", "&quot", "&notin", "&not", "&#", "&#x", "&#x27;", "&#x2F;", "&#x3c;"])
        return rng.choice(SIGNS)
    for _ in range(count):
        yield rng.choice("mtdsqauEETTTAAA") + "".join(piece() for _ in range(rng.randrange(7)))


def main():
    names = sorted(n[1:] for n in json.load(open(sys.argv[1])))
    driver = sys.argv[2]
    if sys.argv[3:] == ["--store"]:
        return store(driver, [*every(names), *drawn(names, random.Random(1), 1500)])
    reference, entities, seed, count = sys.argv[3:]
    texts = [*every(names), *drawn(names, random.Random(int(seed)), int(count))]
    bad = 0
    web = [t for t in texts if t[0] in "TA"]
    rest = [t for t in texts if t[0] not in "TA"]
    for command, some in ((["node", os.path.join(HERE, "node.mjs"), os.path.join(entities, "dist/index.js")], web), ([reference], rest)):
        for t, a, b in zip(some, ask([driver], some), ask(command, some), strict=True):
            if a != b:
                bad += 1
                if bad <= 20:
                    print(ascii(t), ascii(a), ascii(b))
    plain = [t for t in texts if t[0] not in "ETA" and not (t[0] == "u" and any(c < " " and c not in "\t\n\f\r" for c in t))]
    plain = [t for t in plain if "\\" not in t]
    written = [a.replace("\\n", "\n") for a in ask([driver], plain)]
    for m in "ETA":
        for t, a in zip(plain, ask([driver], [m + w for w in written]), strict=True):
            if a.replace("\\n", "\n") != t[1:]:
                bad += 1
                if bad <= 20:
                    print("read back:", ascii(t), ascii(a))
    print(f"{len(texts)} texts, {bad} differ; {len(plain)} read back in three manners")
    sys.exit(bad > 0)


def store(driver, texts):
    print("# Every name of the standard's table in each manner, then drawn texts: a letter for the place or the manner, a text, \\xff | the answers. The others that tests/reference/compare.py names give the same")
    answers = ask([driver], texts)
    for i in range(0, len(texts), 500):
        print("|%s|%s" % ("".join(escaped(t) + "\\xff" for t in texts[i:i + 500]), "".join(escaped(a) + "\\n" for a in answers[i:i + 500])))


def escaped(s):
    return "".join({"\\": "\\\\", "|": "\\x7c"}.get(c, c if 32 <= ord(c) < 127 else "".join("\\x%02x" % b for b in c.encode())) for c in s)


main()
