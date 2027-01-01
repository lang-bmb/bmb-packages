#!/usr/bin/env python3
"""The table of `src/commonmark_fold.bmb`: reads https://www.unicode.org/Public/18.0.0/ucd/CaseFolding.txt and writes its full folding beyond
ASCII as a Rust table, which `rust2bmb --tables -o src fold.rs commonmark_fold=FOLDS:by_key` turns into the unit.

usage: table.py CaseFolding.txt > fold.rs"""
import sys

rows = []
for line in open(sys.argv[1], encoding="utf-8"):
    f = [x.strip() for x in line.split("#")[0].split(";")]
    if len(f) > 2 and f[1] in "CF" and int(f[0], 16) > 127:
        rows.append((int(f[0], 16), *([int(x, 16) for x in f[2].split()] + [0, 0])[:3]))
print(f"pub static FOLDS: [(u32, u32, u32, u32); {len(rows)}] = [")
for r in sorted(rows):
    print("    (%d, %d, %d, %d)," % r)
print("];")
