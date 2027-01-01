#!/usr/bin/env python3
"""Each `.md` file below the directories through the program and through comrak with the extensions of GitHub, what is not trusted kept in.

usage: files.py MARKDOWN REFERENCE DIRECTORY.."""
import collections
import os
import re
import subprocess
import sys

CLEAN = re.compile(rb"<script|<iframe|<style|<img[^>]* on|javascript:", re.I)


def boxes(page):
    return re.sub(rb'(disabled="" />)\s+', rb"\1 ", page)


def main():
    program, reference, *places = sys.argv[1:]
    told, seen = collections.Counter(), set()
    for path in sorted(os.path.join(at, f) for p in places for at, _, fs in os.walk(p) for f in fs if f.endswith(".md")):
        text = open(path, "rb").read()
        try:
            text.decode()
        except UnicodeDecodeError:
            continue
        if text in seen or text.startswith(b"\xef\xbb\xbf"):
            continue
        seen.add(text)
        page = subprocess.run([program, "--unsafe", path], stdout=subprocess.PIPE, check=True).stdout
        safe = subprocess.run([program, path], stdout=subprocess.PIPE, check=True).stdout
        out = subprocess.run([reference, "github"], input=b"H" + text + b"\xff", stdout=subprocess.PIPE, check=True).stdout
        other = re.sub(rb"\\(.)", lambda m: b"\n" if m[1] == b"n" else m[1], out.rstrip(b"\n"))
        told["files"] += 1
        told["bytes"] += len(text)
        told["tables"] += page.count(b"<table>")
        told["pages that differ for a text not trusted"] += page != safe
        told["empty pages"] += page != b"" == safe
        if boxes(page) != boxes(other):
            told["differ"] += 1
            print(path)
    print(dict(told))


main()
