#!/usr/bin/env python3
"""The same random texts for `tests/driver.bmb` and for the origin. The letters are drawn kind by kind from the origin's own tables, so that every rule is met.

usage: random_.py RUST2BMB TABLES.rs DRIVER REFERENCE SEED COUNT"""
import json
import random
import subprocess
import sys


def main():
    tool, tables, driver, reference, seed, count = sys.argv[1:]
    rng = random.Random(int(seed))
    kinds = {}
    for name in ("grapheme_cat_table", "word_cat_table", "emoji_cat_table", "N_table", "Alphabetic_table"):
        for row in json.loads(subprocess.run([tool, "--tables", tables, name], check=True, capture_output=True).stdout):
            kinds.setdefault(row[2] if len(row) > 2 else name, []).append(row[:2])
    kinds["linkers"] = [[c, c] for c in (0x94D, 0x9CD, 0x1039, 0x1CF5, 0x1CF6, 0xA9C0, 0x11F42, 0x200C)]
    kinds["others"] = [[0x20, 0x7E], [0x4E00, 0x9000], [0x378, 0x379], [0xFFFD, 0xFFFF]]
    names = sorted(kinds)

    def letter(some):
        a, b = rng.choice(kinds[rng.choice(some)])
        c = rng.randint(a, b)
        return "" if c == 30 or 0xD800 <= c < 0xE000 else chr(c)

    bad = 0
    texts = []
    for _ in range(int(count)):
        some = rng.sample(names, rng.randint(1, 5))
        texts.append("".join(letter(some) for _ in range(rng.randint(1, 14))))
    for what in "gw":
        data = (what + "".join(t + "\x1e" for t in texts)).encode()
        got, want = (subprocess.run([p], input=data, capture_output=True, check=True).stdout.decode().split("\n") for p in (driver, reference))
        for t, g, w in zip(texts, got, want, strict=False):
            if g != w:
                bad += 1
                if bad < 9:
                    print(what, ascii(t), "here:", g, "origin:", w)
        bad += len(got) != len(want)
    print("%d texts, %d answers that differ" % (len(texts), bad))
    sys.exit(bad > 0)


main()
