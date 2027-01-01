#!/usr/bin/env python3
"""The table of `src/github_slugger_lower.bmb`: reads https://www.unicode.org/Public/16.0.0/ucd/UnicodeData.txt and writes its small letters
beyond ASCII as a Rust table, which `rust2bmb --tables -o src lower.rs github_slugger_lower=LOWER:by_key` turns into the unit.

usage: table.py UnicodeData.txt > lower.rs"""
import sys

rows = []
for line in open(sys.argv[1], encoding="utf-8"):
    f = line.split(";")
    if f[13] and int(f[0], 16) > 127:
        rows.append((int(f[0], 16), int(f[13], 16)))
print(f"pub static LOWER: [(u32, u32); {len(rows)}] = [")
for r in sorted(rows):
    print("    (%d, %d)," % r)
print("];")
