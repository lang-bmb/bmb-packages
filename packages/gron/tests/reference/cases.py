#!/usr/bin/env python3
"""Writes reference.txt: what gron 0.7.1 (Go) writes for its own test data and for texts drawn at random.

usage: cases.py GRON TESTDATA > ../reference.txt
"""
import json
import os
import random
import subprocess
import sys

R = random.Random(20270101)
CHARS = ["a", "b", "Z", "_", "$", "1", "0", "-", " ", ".", "[", "]", '"', "\\", "/", "\n", "\t", "é", "한", "글", "名", "٣", "😀", "=", ";", "{", "<", "&", "'", "\u0301"]
WORDS = ["if", "new", "a", "b", "yield", "await", "json", "1", "10", "2", ""]


def text():
    return "".join(R.choice(CHARS) for _ in range(R.choice([0, 1, 1, 2, 2, 3, 6])))


def quoted(s):
    out = '"'
    for c in s:
        r = R.random()
        if c in '"\\\n\t':
            out += json.dumps(c)[1:-1]
        elif c == "/" and r < 0.3:
            out += "\\/"
        elif r < 0.1:
            out += json.dumps(c)[1:-1] if ord(c) > 127 else "\\u%04X" % ord(c)
        else:
            out += c
    return out + '"'


def blank():
    return R.choice(["", "", "", " ", "\n ", "\t"])


def value(d):
    k = R.randrange(9 if d else 6)
    if k == 0:
        return R.choice(["null", "true", "false"])
    if k == 1:
        return R.choice(["0", "-0", "1", "2.50", "1e3", "-1.5E-7", "123456789012345678901234567890", "1.0"])
    if k < 6:
        return quoted(text())
    if k == 6:
        return "[" + blank() + ("," + blank()).join(value(d - 1) for _ in range(R.randrange(R.choice([3, 13])))) + blank() + "]"
    return "{" + blank() + ("," + blank()).join(quoted(R.choice([text(), R.choice(WORDS)])) + blank() + ":" + blank() + value(d - 1) for _ in range(R.randrange(7))) + blank() + "}"


def lines(gron, t):
    f = run(gron, "g", t.encode()).decode().split("\n")[:-2]
    f = [x for x in f if R.random() < 0.7] or f
    if R.random() < 0.5:
        R.shuffle(f)
    for _ in range(R.randrange(3)):
        i = R.randrange(len(f))
        c = R.randrange(4)
        if c == 0:
            f.insert(R.randrange(len(f) + 1), f[i].split(" = ")[0] + " = " + R.choice(["1", "null", "[]", "{}", '"z"', "true"]) + ";")
        elif c == 1:
            f.insert(i, R.choice(["--", "", "-x"]))
        elif c == 2:
            f[i] = f[i].replace(" = ", R.choice(["=", "  =  "]), 1)
        else:
            f[i] += R.choice([" ", "x", " // c"])
    return "\n".join(f) + R.choice(["", "\n"])


def run(gron, how, t):
    p = subprocess.run([gron, "-m"] + (["-u"] if how == "u" else []), input=t, capture_output=True)
    if b"unexpected data type" in p.stderr:
        return None
    return (p.stdout if p.returncode == 0 else b"!\n") + b".\n"


def escaped(b):
    out = ""
    for c in b:
        ch = chr(c)
        if ch == "\\":
            out += "\\\\"
        elif ch == "\n":
            out += "\\n"
        elif 32 <= c < 127 and ch not in "|#":
            out += ch
        else:
            out += "\\x%02x" % c
    return out


def main():
    gron, data = sys.argv[1], sys.argv[2]
    todo = []
    for name in sorted(os.listdir(data)):
        if name.startswith(("big", "large", "github")) or "stream" in name or name.endswith(".jgron"):
            continue
        with open(os.path.join(data, name), "rb") as f:
            todo.append(("u" if name.endswith(".gron") else "g", f.read()))
    for _ in range(500):
        todo.append(("g", (blank() + value(4) + blank()).encode()))
        todo.append(("u", lines(gron, value(3)).encode()))
    for t in ["", "{", "[1,]", "nul", '"\x01"', "{\"a\" 1}"]:
        todo.append(("g", t.encode()))
    for t in ["json.a = 1;\njson[0] = 2;", "json = [];\njson.a = 1;", "json = {};\njson = 1;", "json.a = 1", "json.1 = 1;", "json[a] = 1;", 'json["a] = 1;', "json = tru;", "a = 1;\nb = 2;", "a = 1;", "[0] = 1;", ".a = 1;", "--\n", ""]:
        todo.append(("u", t.encode()))
    print("# Written by tests/reference/cases.py: `g` or `u`, a text, and a byte 30 | what gron 0.7.1 writes with -m, or with -m -u, and `!` where it refuses")
    for how, t in todo:
        if how == "u" and any(x.strip() and x[:1] != b"-" and b"=" not in x for x in t.split(b"\n")):
            continue  # a line of one word passes without a word there, see ORIGIN.md
        a = run(gron, how, t)
        if a is not None:
            print("|%s|%s" % (escaped(how.encode() + t + b"\x1e"), escaped(a)))


main()
