#!/usr/bin/env python3
"""The same random names for `tests/driver.bmb` and for the origin. The labels are drawn from the letters that the rules name: every direction
and way of joining, marks, viramas, the joiners, mapped and refused letters, hyphens at each place, labels in Punycode, right and spoiled.

The origin with its data of today knows Unicode 16; letters that are new since are not drawn.

usage: random_.py TABLES.rs IdnaMappingTable.txt DRIVER REFERENCE SEED COUNT"""
import random
import re
import subprocess
import sys


def main():
    tables, mapping, driver, reference, seed, count = sys.argv[1:]
    rng = random.Random(int(seed))
    kinds = {}
    for a, b, k in re.findall(r"\((\d+), (\d+), (\w+::\w+)\)", open(tables).read()):
        kinds.setdefault(k, []).append((int(a), int(b)))
    names = sorted(kinds)
    new = set()
    for a, b in re.findall(r"(?m)^(\w+)(?:\.\.(\w+))?[^#\n]*# 1[78]\.", open(mapping, encoding="utf-8").read()):
        new.update(range(int(a, 16), int(b or a, 16) + 1))

    def letter(k):
        while True:
            c = rng.randint(*rng.choice(kinds[k]))
            if c not in new:
                return c

    def label():
        k = rng.randrange(10)
        some = [rng.choice(names) for _ in range(rng.randint(1, 2))]
        if k == 0:
            return [rng.choice(b"abz059-") for _ in range(rng.choice((0, 1, 3, 5, 62, 63, 64)))]
        if k == 1:
            return [letter(rng.choice(("Direction::R", "Direction::AL"))) if i % 3 == 0 else letter(rng.choice(("Direction::NSM", "Direction::EN", "Direction::AN", "Direction::ES", "Direction::AL"))) for i in range(rng.randint(1, 6))]
        if k == 2:
            return [letter(rng.choice(("Joining::D", "Joining::L", "Joining::R"))), *([letter("Joining::T")] * rng.randrange(3)), 0x200C, *([letter("Joining::T")] * rng.randrange(3)), letter(rng.choice(("Joining::D", "Joining::R", "Joining::T")))]
        if k == 3:
            return [rng.randint(0x905, 0x939), rng.choice((0x94D, 0x93E)), rng.choice((0x200C, 0x200D))] + [rng.randint(0x905, 0x939)] * rng.randrange(2)
        if k == 4:
            return [rng.choice(b"ab-"), rng.choice(b"ab"), 45, 45, rng.choice(b"ab-")] + [rng.choice((0x61, 0xE9))] * rng.randrange(2)
        if k == 5:
            v = list(b"xn--" + "".join(map(chr, filter(lambda c: not 0xD800 <= c < 0xE000, (letter(rng.choice(some)) for _ in range(rng.randint(1, 4)))))).lower().encode("punycode"))
            if rng.randrange(3) == 0:
                v[rng.randrange(4, len(v) + 1):] = [rng.choice(b"abz09-")]
            return v
        if k == 9:
            v = list(b"xn--abc")
            v[rng.randrange(4)] = rng.choice(b"xn-a")
            return v
        if k == 6:
            return [0x61, letter("Direction::NSM")]
        if k == 7:
            return [rng.randint(0xAC00, 0xD7A3) for _ in range(rng.randint(1, 30))]
        return [letter(rng.choice(some + ["Status::Mapped"])) for _ in range(rng.randint(1, 5))]

    names_ = []
    for _ in range(int(count)):
        v = []
        for i in range(rng.randint(1, 3)):
            v += ([rng.choice((0x2E, 0x2E, 0x3002))] if i else []) + label()
        names_.append(rng.choice("sl") + "".join(chr(c) for c in v if c != 10 and not 0xD800 <= c < 0xE000))
    got, want = (subprocess.run([p], input="".join(n + "\n" for n in names_).encode(), capture_output=True, check=True).stdout.decode().split("\n") for p in (driver, reference))
    bad = good = 0
    for n, g, w in zip(names_, got, want, strict=True) if len(got) == len(want) == len(names_) else zip(names_, got, want, strict=False):
        if any(ord(c) in new for c in g):  # one that a spoiled label says
            continue
        for x, y in zip(g.split("\t"), w.split("\t"), strict=True):
            good += y != "\ufffd"
            if (x[:1] == "\ufffd") != (y == "\ufffd") or y != "\ufffd" and x != y:
                bad += 1
                if bad < 12:
                    print(ascii(n), "here:", ascii(x), "origin:", ascii(y))
    print("%d names, %d answers that are no error, %d that differ" % (len(names_), good, bad))
    sys.exit(bad > 0)


main()
