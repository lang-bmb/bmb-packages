#!/usr/bin/env python3
"""Asks json-patch 6.0.0 (`tests/reference`) and the port (`tests/driver.bmb`) for documents after patches.

usage: cases.py ORIGIN PORT SEED COUNT    compares the documents as values; each also applies the patch that the other
                                          makes of two documents
       cases.py ORIGIN --store SEED COUNT > ../reference.txt

A document is drawn with names that a pointer has to escape, with the same name twice, with blanks and with several
ways to write a text or a number. The pointers of a patch lead to places of it, or a little off.
"""
import importlib.util
import json
import os
import random
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
SPEC = importlib.util.spec_from_file_location("compare", f"{HERE}/../../../../tools/reference/compare.py")
compare = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(compare)

NAMES = ["a", "b", "", "~", "/", "a/b", "~1", "0", "1", "-", 'q"', "é", "😀", "\\", "\n"]
LEAVES = ["null", "true", "false", "0", "-0", "1", "1.0", "10e-1", "0.10", "1e2", "100", "-3", "18446744073709551615",
          '""', '"x"', '"\\u0078"', '"é"', '"\\u00e9"', '"\\ud83d\\ude00"', '"😀"', '"a\\/b"', "[]", "{}"]


def text(r, s):
    """The string s in one of the ways to write it."""
    return json.dumps(s, ensure_ascii=r.random() < 0.3)


def blank(r):
    return r.choice(["", "", "", "", " ", "\n  ", "\t"])


def value(r, deep):
    """A JSON text, and the pointers to what it holds."""
    c = r.random()
    if deep == 0 or c < 0.3:
        return r.choice(LEAVES), [""]
    at, parts = [""], []
    for k in range(r.randrange(4)):
        v, inner = value(r, deep - 1)
        if c < 0.65:
            step = str(k)
        else:
            name = r.choice(NAMES)
            step = name.replace("~", "~0").replace("/", "~1")
            v = text(r, name) + blank(r) + ":" + blank(r) + v
        at += ["/" + step + p for p in inner]
        parts.append(blank(r) + v + blank(r))
    ends = "[]" if c < 0.65 else "{}"
    return ends[0] + (",".join(parts) or blank(r)) + ends[1], at


def pointer(r, at):
    p = r.choice(at)
    c = r.random()
    if c < 0.35:
        name = r.choice(NAMES).replace("~", "~0").replace("/", "~1")
        p = r.choice([p, p.rpartition("/")[0]]) + "/" + r.choice([name, "-", "0", "1", "2", "3", "01", "+1", "1e0", "99999999999999999999"])
    elif c < 0.37:
        p += r.choice(["~", "~2", "x", "/~"])
    return p


def operation(r, at):
    kind = r.choice(["add", "add", "remove", "replace", "move", "copy", "test"])
    o = {"op": kind, "path": pointer(r, at)}
    if kind in ("move", "copy"):
        o["from"] = pointer(r, at)
    fields = [f"{text(r, k)}{blank(r)}:{text(r, v)}" for k, v in o.items()]
    if kind in ("add", "replace", "test") and r.random() < 0.99:
        fields.append('"value":' + blank(r) + value(r, 1)[0])
    r.shuffle(fields)
    return "{" + ",".join(fields) + "}"


def question(r):
    doc, at = value(r, r.randrange(1, 4))
    doc = blank(r) + doc + blank(r)
    if r.random() < 0.01:
        doc = doc[: r.randrange(len(doc) + 1)]
    return doc, "[" + ",".join(operation(r, at) for _ in range(r.choice([1, 1, 1, 2, 3, 5]))) + "]"


def same(a, b):
    """Whether two values that `json` read are one: a number is not a `bool`."""
    if isinstance(a, bool) or isinstance(b, bool):
        return a is b
    if isinstance(a, (int, float)) and isinstance(b, (int, float)):
        return a == b
    if type(a) is not type(b):
        return False
    if isinstance(a, list):
        return len(a) == len(b) and all(map(same, a, b))
    if isinstance(a, dict):
        return a.keys() == b.keys() and all(same(a[k], b[k]) for k in a)
    return a == b


def patches(r, origin, port, count):
    """Of pairs of documents, half of them alike: whether the patch of each program leads the other to the second."""
    pairs = []
    while len(pairs) < count:
        a, at = value(r, r.randrange(1, 4))
        b = value(r, r.randrange(1, 4))[0]
        if r.random() < 0.6:
            b = compare.ask(origin, [[b"apply", a.encode(), ("[" + operation(r, at) + "]").encode()]])[0].decode()
        if b != "E":
            pairs.append((a.encode(), b.encode()))
    for maker, other in ((origin, port), (port, origin)):
        made = compare.ask(maker, [[b"diff", a, b] for a, b in pairs])
        ends = compare.ask(other, [[b"apply", a, p] for (a, _), p in zip(pairs, made)])
        bad = [(a, b, p, e) for (a, b), p, e in zip(pairs, made, ends)
               if p in (None, b"E") or e in (None, b"E") or not same(json.loads(e), json.loads(b))]
        for x in sorted(bad, key=lambda x: len(x[0]) + len(x[1]))[:6]:
            print(*x, sep="\n   ")
        print("%d patches of %s, %d bytes, %d do not lead to the second document"
              % (count, os.path.basename(maker), sum(len(p or b"") for p in made), len(bad)))
        if bad:
            sys.exit(1)


def main():
    origin, port, seed, count = sys.argv[1], sys.argv[2], int(sys.argv[3]), int(sys.argv[4])
    r = random.Random(seed)
    qs = [question(r) for _ in range(count)]
    asked = [[b"apply", d.encode(), p.encode()] for d, p in qs]
    first = compare.ask(origin, asked)
    if port == "--store":
        kept = sum(a != b"E" for a in first)
        for (d, p), a in zip(qs, first):
            kept -= a == b"E"
            if a == b"E" and kept < 0:
                continue
            q = [b"gives", d.encode(), p.encode(), b"" if a == b"E" else a]
            print("|%s|%s" % (compare.escaped(compare.form(q)), compare.escaped(b"1\nE" if a == b"E" else b"1\nT")))
        return
    second = compare.ask(port, asked)
    bad = [(d, p, a, b) for (d, p), a, b in zip(qs, first, second)
           if a != b and (b"E" in (a, b) or a is None or b is None or not same(json.loads(a), json.loads(b)))]
    for d, p, a, b in sorted(bad, key=lambda x: len(x[0]) + len(x[1]))[:12]:
        print(repr(d), p, "\n   origin", a, "\n   port  ", b)
    print("%d patches, %d applied, %d different" % (count, sum(a != b"E" for a in first), len(bad)))
    if bad:
        sys.exit(1)
    patches(r, origin, port, count // 20)


main()
