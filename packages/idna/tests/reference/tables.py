#!/usr/bin/env python3
"""The tables of the package as Rust source for `rust2bmb --tables`, from the files of Unicode 18: idna/IdnaMappingTable.txt,
ucd/extracted/DerivedBidiClass.txt, ucd/extracted/DerivedJoiningType.txt.

usage: tables.py IdnaMappingTable.txt DerivedBidiClass.txt DerivedJoiningType.txt > TABLES.rs"""
import re
import sys

LONG = {"Left_To_Right": "L", "Right_To_Left": "R", "Arabic_Letter": "AL", "European_Terminator": "ET"}


def rows(path):
    for line in open(path, encoding="utf-8"):
        line = line.split("#")[0].strip()
        if line:
            f = [x.strip() for x in line.split(";")]
            a, _, b = f[0].partition("..")
            yield int(a, 16), int(b or a, 16), f[1:]


def runs(of):
    """(from, to, what) of the code points whose value is not None"""
    out, a = [], 0
    for c in range(1, len(of) + 1):
        if c == len(of) or of[c] != of[a]:
            if of[a] is not None:
                out.append((a, c - 1, of[a]))
            a = c
    return out


def main():
    mapping, bidi, joining = sys.argv[1:]
    status, mapped, letters, at = [None] * 0x110000, [], [], {}
    for a, b, f in rows(mapping):
        if f[0] not in ("valid", "deviation"):
            status[a:b + 1] = [{"disallowed": "Refused", "ignored": "Dropped", "mapped": "Mapped"}[f[0]]] * (b + 1 - a)
        if f[0] == "mapped":
            to = tuple(int(x, 16) for x in f[1].split())
            if to not in at:
                at[to] = len(letters)
                letters += to
            mapped += [(c, at[to], len(to)) for c in range(a, b + 1)]
    direction = ["L"] * 0x110000
    for a, b, what in re.findall(r"^# @missing: (\w+)\.\.(\w+); (\w+)", open(bidi, encoding="utf-8").read(), re.M):
        direction[int(a, 16):int(b, 16) + 1] = [LONG[what]] * (int(b, 16) + 1 - int(a, 16))
    for a, b, f in rows(bidi):
        direction[a:b + 1] = [f[0]] * (b + 1 - a)
    joins = [None] * 0x110000
    for a, b, f in rows(joining):
        joins[a:b + 1] = [f[0]] * (b + 1 - a)
    joins = [None if j == "C" else j for j in joins]
    for name, kind, other, table in (("STATUS", "Status", "Valid", runs(status)), ("DIRECTION", "Direction", "L", runs([None if d == "L" else d for d in direction])), ("JOINING", "Joining", "U", runs(joins))):
        print("enum %s { %s }" % (kind, ", ".join(sorted({k for _, _, k in table} | {other}))))
        print("const %s: &[(u32, u32, %s)] = &[%s];" % (name, kind, ", ".join("(%d, %d, %s::%s)" % (a, b, kind, k) for a, b, k in table)))
    print("const MAPPED: &[(u32, u16, u8)] = &[%s];" % ", ".join("(%d, %d, %d)" % m for m in sorted(mapped)))
    print("const LETTERS: &[u32] = &[%s];" % ", ".join(map(str, letters)))


main()
