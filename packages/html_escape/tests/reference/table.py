#!/usr/bin/env python3
"""The table of `src/html_escape_names.bmb`: reads https://html.spec.whatwg.org/entities.json and writes it as a Rust table, which
`rust2bmb --tables -o src entities.rs html_escape_names=ENTITIES:by_key` turns into the unit.

usage: table.py entities.json > entities.rs"""
import json
import sys

rows = sorted((n[1:], *(v["codepoints"] + [0])[:2]) for n, v in json.load(open(sys.argv[1])).items())
print(f"pub static ENTITIES: [(&str, u32, u32); {len(rows)}] = [")
for n, a, b in rows:
    print(f'    ("{n}", {a}, {b}),')
print("];")
