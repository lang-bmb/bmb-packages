#!/usr/bin/env python3
"""The tests of Unicode that the origin carries (`tests/testdata/mod.rs`, read by `rust2bmb --tables`), for `tests/driver.bmb`.

usage: cases.py RUST2BMB MOD.rs > ../cases.txt"""
import json
import subprocess
import sys


def table(name):
    return json.loads(subprocess.run([sys.argv[1], "--tables", sys.argv[2], name], check=True, capture_output=True).stdout)


def text(s):
    return "".join({"\\": "\\\\", "|": "\\x7c", "\n": "\\n"}.get(c, c if 32 <= ord(c) < 127 else "".join("\\x%02x" % b for b in c.encode())) for c in s)


def ends(pieces):
    out, n = [], 0
    for p in pieces:
        n += len(p.encode())
        out.append(n)
    return out


def main():
    print("# The test data of Unicode 18 as the origin carries it, 40 texts to a line, each ended by a byte 30 | where the pieces end")
    for what, rows in (("g", [(r[0], r[1]) for r in table("TEST_SAME") + table("TEST_DIFF")]), ("b", table("TEST_WORD"))):
        assert all("\x1e" not in t and "".join(p) == t for t, p in rows)
        for i in range(0, len(rows), 40):
            part = rows[i:i + 40]
            print("|%s%s|%s" % (what, "".join(text(t) + "\\x1e" for t, _ in part), "".join("".join("%d " % e for e in ends(p)) + "\\n" for _, p in part)))
    for t, want in WORDS:
        print("|w%s\\x1e|%s\\n" % (text(t), want))


WORDS = [("Hello, can't 3.2%", "5* 6 7 12* 13 16* 17 "), ("", ""), ("\u00e9t\u00e9 \u6771\u4eac", "5* 6 9* 12* "), ("_ \u2163", "1 2 5* ")]


main()
