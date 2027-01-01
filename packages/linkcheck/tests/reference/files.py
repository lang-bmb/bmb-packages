#!/usr/bin/env python3
"""The Markdown files below a directory asked of the program and of this script, which takes the HTML from comrak, reads it with Python's
html.parser, and the names of the headings from comrak too. Without a .gitignore in the directory: this script reads none.

usage: files.py LINKCHECK COMMONMARK_REFERENCE SLUGGER_REFERENCE DIRECTORY"""
import functools
import html.parser
import os
import re
import subprocess
import sys
import urllib.parse


class Reader(html.parser.HTMLParser):
    def __init__(self):
        super().__init__()
        self.links, self.names, self.titles, self.within = [], set(), [], False

    def handle_starttag(self, tag, attrs):
        if re.fullmatch("h[1-6]", tag):
            self.within = True
            self.titles.append("")
        for k, v in attrs:
            if v and k in ("href", "src"):
                self.links.append(v)
            if v and k in ("id", "name"):
                self.names.add(v)

    def handle_endtag(self, tag):
        if re.fullmatch("h[1-6]", tag):
            self.within = False

    def handle_data(self, data):
        if self.within:
            self.titles[-1] += data.replace("\n", " ")


@functools.cache
def page(path):
    text = open(path, "rb").read()
    out = subprocess.run([sys.argv[2], "github"], input=b"H" + text + b"\xff", stdout=subprocess.PIPE, check=True).stdout.decode()
    r = Reader()
    r.feed(re.sub(r"\\(.)", lambda m: "\n" if m[1] == "n" else m[1], out.rstrip("\n"), flags=re.S))
    r.close()
    data = ("".join(t + "\n" for t in r.titles)).encode() + b"\xff"
    r.names |= set(subprocess.run([sys.argv[3]], input=data, stdout=subprocess.PIPE, check=True).stdout.decode().split("\n")[:-2])
    return r


def lost(path):
    for link in page(path).links:
        if re.match(r"//|[^/#?:]+:", link):
            continue
        name, _, place = link.partition("#")
        name = urllib.parse.unquote(name.partition("?")[0])
        full = path if not name else "." + name if name[0] == "/" else os.path.join(os.path.dirname(path), name)
        if not os.path.exists(full):
            yield f"{path}: {link}: there is no such file"
        elif place and full.endswith((".md", ".markdown")) and urllib.parse.unquote(place) not in page(full).names:
            yield f"{path}: {link}: the file has no such heading"


def main():
    for i in (1, 2, 3):
        sys.argv[i] = os.path.abspath(sys.argv[i])
    os.chdir(sys.argv[4])
    mine = subprocess.run([sys.argv[1]], stdout=subprocess.PIPE).stdout.decode().split("\n")[:-1]
    paths = []
    for at, dirs, files in os.walk("."):
        dirs[:] = [d for d in dirs if d[0] != "."]
        paths += [os.path.join(at, f)[2:] for f in files if f[0] != "." and f.endswith((".md", ".markdown"))]
    other = [x for p in paths for x in lost(p)]
    only, missed = sorted(set(mine[:-1]) - set(other)), sorted(set(other) - set(mine[:-1]))
    print(f"{mine[-1]}; {len(paths)} files, {len(other)} lost here; only the program: {only[:9]}; only here: {missed[:9]}")
    sys.exit(bool(only or missed or len(other) != len(mine) - 1))


main()
