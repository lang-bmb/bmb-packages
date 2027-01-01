#!/usr/bin/env python3
"""Checks what the program does to files and how it ends, and then lets each step of changing one fail (`tools/reference/faults.py`).

usage: files.py JSONPATCH"""
import importlib.util
import os
import subprocess
import sys
import tempfile

HERE = os.path.dirname(os.path.abspath(__file__))
SPEC = importlib.util.spec_from_file_location("faults", f"{HERE}/../../../../tools/reference/faults.py")
faults = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(faults)

MARK = b"\xef\xbb\xbf"
DOC = b'{\n  "a": 1.50,\n  "b": [1, 2]\n}\n'
NEW = b'{\n  "a": 1.50,\n  "b": [1, 7]\n}\n'
PATCH = b'[{"op":"replace","path":"/b/1","value":7}]'
NONE = b'[{"op":"replace","path":"/b/1","value":7},{"op":"remove","path":"/c"}]'
SAME = b'[{"op":"test","path":"/a","value":1.5}]'
# Arguments, the files before, what it reads, its end, what it writes, the files that are others then, and a part of what it says.
CASES = [
    (["d", "p"], {"d": DOC, "p": PATCH}, b"", 0, NEW, {}, b""),
    (["d"], {"d": DOC}, PATCH, 0, NEW, {}, b""),
    (["-", "p"], {"p": PATCH}, DOC, 0, NEW, {}, b""),
    (["d", "p"], {"d": b"[1]", "p": b"[]"}, b"", 0, b"[1]\n", {}, b""),
    (["d", "p"], {"d": MARK + DOC, "p": MARK + PATCH}, b"", 0, NEW, {}, b""),
    (["-i", "d", "p"], {"d": DOC, "p": PATCH}, b"", 0, b"", {"d": NEW}, b""),
    (["-i", "d", "p"], {"d": MARK + DOC, "p": PATCH}, b"", 0, b"", {"d": MARK + NEW}, b""),
    (["-ib", "d", "p"], {"d": DOC, "p": PATCH, "d.orig": b"older"}, b"", 0, b"", {"d": NEW, "d.orig": DOC}, b""),
    (["-i", "d", "p"], {"d": DOC, "p": SAME, "d.jsonpatch-old": b"x"}, b"", 0, b"", {}, b""),
    (["-i", "d", "p"], {"d": DOC, "p": PATCH, "d.jsonpatch-old": b"x"}, b"", 2, b"", {}, b"d.jsonpatch-old"),
    (["-ib", "d", "p"], {"d": DOC, "p": PATCH, "d.orig.new": b"x"}, b"", 2, b"", {}, b"d.orig.new"),
    (["-i", "d", "p"], {"d": DOC, "p": NONE}, b"", 2, b"", {}, b"operation 1"),
    (["-ib", "d", "p"], {"d": DOC, "p": NONE}, b"", 2, b"", {}, b"operation 1"),
    (["-i", "-", "p"], {"p": PATCH}, DOC, 2, b"", {}, b"must be a file"),
    (["d", "p"], {"d": DOC + b"x", "p": PATCH}, b"", 2, b"", {}, b"d: this is no JSON text"),
    (["d", "p"], {"d": DOC, "p": b"{}"}, b"", 2, b"", {}, b"p: this is no JSON Patch"),
    (["d", "p"], {"d": DOC, "p": b"\xff"}, b"", 2, b"", {}, b"p: this is not UTF-8"),
    (["d", "p"], {"d": DOC}, b"", 2, b"", {}, b"p: "),
    (["-d", "d", "p"], {"d": DOC, "p": NEW}, b"", 1, PATCH + b"\n", {}, b""),
    (["-d", "d", "p"], {"d": DOC, "p": b'{"b":[1,2],"a":15e-1}'}, b"", 0, b"", {}, b""),
    (["-d", "d", "p"], {"d": DOC, "p": b"{"}, b"", 2, b"", {}, b"no JSON text"),
    (["-p", "/b", "d", "p"], {"d": DOC, "p": NEW}, b"", 0, b"[1, 2]\n[1, 7]\n", {}, b""),
    (["-p", "/b", "p", "d"], {"d": DOC, "p": b"[]"}, b"", 1, b"[1, 2]\n", {}, b"p: the pointer names nothing"),
    (["-p", "b", "d"], {"d": DOC}, b"", 2, b"", {}, b"the pointer"),
    (["-q", "$.b[*]", "d"], {"d": DOC}, b"", 0, b"[1,2]\n", {}, b""),
    (["-q", "$.b[*]", "--paths", "d"], {"d": DOC}, b"", 0, b"$['b'][0]\n$['b'][1]\n", {}, b""),
    (["-q", "$.b[", "d"], {"d": DOC}, b"", 2, b"", {}, b"no JSONPath query"),
    (["-q", "$.b", "-"], {}, DOC, 0, b"[[1, 2]]\n", {}, b""),
]


def plain(program):
    bad = 0
    for args, files, read, end, out, others, says in CASES:
        with tempfile.TemporaryDirectory(prefix="files-") as d:
            for n, t in files.items():
                with open(d + "/" + n, "wb") as f:
                    f.write(t)
            p = subprocess.run([program] + args, input=read, capture_output=True, cwd=d)
            now = {}
            for n in os.listdir(d):
                with open(d + "/" + n, "rb") as f:
                    now[n] = f.read()
        if (p.returncode, p.stdout, now) != (end, out, {**files, **others}) or says not in p.stderr or (end == 0) != (p.stderr == b"") and end != 1:
            bad += 1
            print(args, files, p, now)
    return bad


def main():
    program = os.path.abspath(sys.argv[1])
    wrong = plain(program)
    print("%d cases, %d bad" % (len(CASES), wrong))
    old = b"[" + b"10, " * 2000 + b"0]\n"
    with tempfile.TemporaryDirectory(prefix="patch-") as d:
        with open(d + "/p", "w") as f:
            f.write('[{"op":"replace","path":"/2000","value":"new"}]')
        wrong += faults.sweep(lambda n: [program, "-i", n, d + "/p"], old, old.replace(b"0]", b'"new"]'), [".jsonpatch-old"])
        wrong += faults.sweep(lambda n: [program, "-i", "-b", n, d + "/p"], old, old.replace(b"0]", b'"new"]'), [".jsonpatch-old", ".orig.new"], ".orig")
    sys.exit(1 if wrong else 0)


main()
