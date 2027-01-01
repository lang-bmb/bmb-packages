#!/usr/bin/env python3
"""Writes the table of the unit from what the origin says of every code point (`tests/reference`, 2 bytes each), as Rust source for `tools/rust2bmb`.

usage: table.py ALL > ROWS.rs; rust2bmb --tables -o ../../src ROWS.rs unicode_category_rows=CATEGORIES:Cn
       table.py ALL --cases > ../cases.txt"""
import hashlib
import sys

NAMES = ["Cc", "Cf", "Cn", "Co", "Cs", "Ll", "Lm", "Lo", "Lt", "Lu", "Mc", "Me", "Mn", "Nd", "Nl", "No", "Pc", "Pd", "Pe", "Pf", "Pi", "Po", "Ps", "Sc", "Sk", "Sm", "So", "Zl", "Zp", "Zs"]


def rows(data):
    kinds = [data[i:i + 2] for i in range(0, len(data), 2)]
    return [(c, k) for c, k in enumerate(kinds) if c == 0 or k != kinds[c - 1]]


def runs(table, name):
    """What the ranges of a name are, by the table."""
    out = []
    for i, (c, k) in enumerate(table):
        end = table[i + 1][0] - 1 if i + 1 < len(table) else 0x10FFFF
        if k.startswith(name):
            if out and out[-1][1] == c - 1:
                out[-1][1] = end
            else:
                out.append([c, end])
    return out


def main():
    with open(sys.argv[1]) as f:
        data = f.read()
    table = rows(data)
    if len(sys.argv) > 2:
        print("# The category of a number, or the ranges of a name: how many, how many characters they hold, the first and the last | by what the origin says of every code point")
        near = sorted({x for c, _ in table[:: len(table) // 60] for x in (c - 1, c, c + 1) if x >= 0} | {0, 65, 0xD7FF, 0xD800, 0xDFFF, 0xE000, 0x10FFFF})
        print("|sum\\n|%s \\n" % " ".join(str(b) for b in hashlib.sha256(data.encode()).digest()))
        for c in near:
            print("|%d\\n|%s\\n" % (c, [k for s, k in table if s <= c][-1]))
        print("|1114112\\n|none\\n")
        for name in NAMES + ["C", "L", "M", "N", "P", "S", "Z"]:
            v = runs(table, name)
            print("|%s\\n|%d %d %d-%d %d-%d\\n" % (name, len(v), sum(b - a + 1 for a, b in v), *v[0], *v[-1]))
        for name in ["", "l", "LU", "Lx", "Luu", "A", "LC"]:
            print("|%s\\n|none\\n" % name)
        return
    print("enum Category { %s }" % ", ".join(NAMES))
    ends = [c - 1 for c, _ in table[1:]] + [0x10FFFF]
    print("const CATEGORIES: &[(char, char, Category)] = &[%s];" % ", ".join("(%d, %d, %s)" % (c, e, k) for (c, k), e in zip(table, ends)))


main()
