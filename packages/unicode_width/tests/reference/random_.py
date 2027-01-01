#!/usr/bin/env python3
"""The same random texts for `tests/driver.bmb` and for the origin. Most letters are those that the rules name, and some of
every class of the table.

usage: random_.py ORIGIN_DIR RUST2BMB CLASSES.rs DRIVER REFERENCE SEED COUNT [--store]    with --store the texts as lines for ../cases.txt"""
import hashlib
import json
import random
import re
import subprocess
import sys

Z, E, A, N, END, RI = (0x200D,) * 2, (0x1F469,) * 2, (0xE0061, 0xE007A), (0xE0030, 0xE0039), (0xE007F,) * 2, (0x1F1E6, 0x1F1FF)
TIFINAGH = [(0x2D31, 0x2D65), (0x2D6F,) * 2]


def one(*c):
    return [(x, x) for x in c]


def whole(rng):
    """A row of letters that a rule is about, from its first to its last."""
    tags = [A] * rng.randint(0, 7) + [N] * rng.randint(0, 4)
    return rng.choice([
        one(0x1F3F4) + tags + [END] + rng.choice([[], [Z, E]]),
        [RI] * rng.randint(1, 6) + [Z, E],
        [RI] * rng.randint(1, 4),
        one(rng.choice([0x2A, 0x23, 0x31, 0x39, 0x1F469]), 0xFE0F, 0x20E3) + [Z, E],
        [(0x1F466, 0x1F469), (0x1F3FB, 0x1F3FF), Z, E],
        [E, Z, E, Z, E],
        [rng.choice(TIFINAGH), (0x2D7F,) * 2, rng.choice(TIFINAGH)],
        [rng.choice(TIFINAGH), Z, rng.choice(TIFINAGH)],
        one(0x1A15, 0x1A17, 0x200D, 0x1A10),
        one(0x5D0, 0x200D, 0x5DC),
        one(0x10C32, 0x200D, 0x10C03),
        one(0x17D2) + [(0x1780, 0x17AF)],
        [(0xA4F8, 0xA4FB), (0xA4FC, 0xA4FD)],
        one(0x644, rng.choice([0x64B, 0x338]), 0x627),
        [(60, 62)] + one(rng.choice([0x301, 0x335]), 0x338) + rng.choice([[], one(0x627)]),
        [(0x2018, 0x201D), (0xFE00, 0xFE02)],
        one(0x2648, 0xFE0E, 0xFE0F),
        one(*(rng.choice([0x16D63, 0x16D67, 0x16D68, 0x16D69]) for _ in range(rng.randint(2, 5)))),
        one(13, 10),
    ])


def main():
    origin, tool, classes, driver, reference, seed, count, *store = sys.argv[1:]
    rng = random.Random(int(seed))
    named = []
    with open(origin + "/src/lookup.rs") as f:
        text = f.read()
    for a, b in re.findall(r"'\\u\{([0-9A-F]+)\}'(?:\.\.='\\u\{([0-9A-F]+)\}')?", text[text.index("fn width_in_generic"):]):
        named.append((int(a, 16), int(b or a, 16)))
    named += [(c, c) for c in (10, 13, 35, 42, 49, 60, 61, 62, 0x200D, 0xFE0E, 0xFE0F, 0xFE00, 0xFE01, 0x338, 0x5DC, 0x627, 0x644, 0x1A10, 0x10C03, 0x1F3F4, 0x1F469, 0x2648, 0x1780)]
    kinds = {}
    for a, b, k in json.loads(subprocess.run([tool, "--tables", classes, "CLASSES"], check=True, capture_output=True).stdout):
        kinds.setdefault(k, []).append((a, b))
    kinds = list(kinds.values())

    def letter(some):
        a, b = rng.choice(some)
        c = rng.randint(a, b)
        return "" if c == 30 or 0xD800 <= c < 0xE000 else chr(c)

    texts = []
    for _ in range(int(count)):
        if rng.random() < 0.6:
            t = ""
            for row in (whole(rng) for _ in range(rng.randint(1, 2))):
                for a, b in row:
                    if rng.random() < 0.06:
                        a, b = rng.choice([(a - 1, a - 1), (b + 1, b + 1), rng.choice(named)])
                    c = rng.choice([a, b, rng.randint(a, b)])
                    t += chr(c) if c != 30 else ""
                    if rng.random() < 0.06:
                        t += chr(rng.choice([0x200D, 0xFE0F, 0xFE0E, 0xFE01, 0xFE00, 0x34F, 0x180F, 0x301]))
            texts.append(t)
            continue
        some = [rng.choice(named) for _ in range(rng.randint(1, 4))] + [rng.choice(rng.choice(kinds)) for _ in range(rng.randint(0, 2))]
        if rng.random() < 0.5:
            some += [(0x200D, 0x200D), (0xFE0F, 0xFE0F)]
        texts.append("".join(letter(some) for _ in range(rng.randint(1, 10))))
    data = "".join(t + "\x1e" for t in texts).encode()
    got, want = (subprocess.run([p], input=data, capture_output=True, check=True).stdout.decode().split("\n") for p in (driver, reference))
    if store:
        every = subprocess.run([reference], input=b"all", capture_output=True, check=True).stdout
        print("# What the origin answers: for the widths of every code point, by their SHA-256, and for %s random texts of `tests/reference/random_.py`, seed %s, 50 to a line" % (count, seed))
        print("|sum|%s\\n" % "".join("%d " % b for b in hashlib.sha256(every).digest()))
        for i in range(0, len(texts), 50):
            part = "".join(t + "\x1e" for t in texts[i:i + 50])
            part = "".join("\\x%02x" % b if b < 32 or b > 126 or b in b"\\|" else chr(b) for b in part.encode())
            print("|%s|%s" % (part, "".join(w + "\\n" for w in want[i:i + 50])))
        return
    bad = 0
    for t, g, w in zip(texts, got, want):
        if g != w:
            bad += 1
            if bad < 9:
                print(ascii(t), "here:", g, "origin:", w)
    bad += len(got) != len(want)
    print("%d texts, %d answers that differ" % (len(texts), bad))
    sys.exit(bad > 0)


main()
