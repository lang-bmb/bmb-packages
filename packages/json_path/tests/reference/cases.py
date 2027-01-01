#!/usr/bin/env python3
"""Asks serde_json_path 0.7.2 (`tests/reference`) and the port (`tests/driver.bmb`) for what queries select.

usage: cases.py ORIGIN PORT SEED COUNT        compares the values, as values, in their order
       cases.py ORIGIN --store SEED COUNT > ../reference.txt
       cases.py PROGRAM --suite cts.json      the compliance suite of RFC 9535

The documents are small and have few names, so that the queries, which are drawn from the grammar, often lead somewhere.
With --store a document is written in the one way in which the origin prints it.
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

NAMES = ["a", "b", "c", "a b", "é", "😀", "'", '"', "\\", "\n", ""]
LEAVES = [None, True, False, 0, 1, 2, -1, 10, 100, "", "a", "b", "ab", "é", "😀x", "a\nb", "a\rb", "1", [], {}]
NUMBERS = ["0", "-0", "1", "1.0", "1e0", "10e-1", "2", "-1", "0.1", "1E2", "100", "1.5"]
PATTERNS = ["a", "a.*", ".", "a.b", "[ab]+", "[^a]", "(a|b)", "a?", "\\\\.", "\\\\p{L}+", "[.]", "(", "b$", "^a", ""]


# With this set also what the origin is known to refuse: a blank before `..`, and a first half of a surrogate pair in
# small letters; and two sides that are both nothing under `<=` and `>=`, which the origin says do not hold, and
# two arrays or objects under `>`, which it says holds when they differ.
ALL = "ALL" in os.environ


def value(r, deep):
    c = r.random()
    if deep == 0 or c < 0.2:
        return r.choice(LEAVES)
    if c < 0.6:
        return [value(r, deep - 1) for _ in range(r.randrange(6))]
    return {r.choice(NAMES[:3] if r.random() < 0.8 else NAMES): value(r, deep - 1) for _ in range(r.randrange(5))}


def blank(r):
    return r.choice([""] * 8 + [" ", "\n", "\t ", "\r"])


def quoted(r, s):
    q = r.choice("'\"")
    out = ""
    for c in s:
        if c == q or c == "\\":
            out += "\\" + c
        elif r.random() < 0.1 or c < " ":
            e = json.dumps(c)[1:-1] if c not in "\"'" else "\\u%04x" % ord(c)
            out += e if ALL or c < "\uffff" else e.replace("d83d", "D83D")
        else:
            out += c
    return q + out + q


def number(r):
    return str(r.choice([0, 0, 1, 1, 2, 3, 5, -1, -1, -2, -3, -7]))


def selector(r, deep):
    c = r.random()
    if c < 0.3:
        return quoted(r, r.choice(NAMES))
    if c < 0.4:
        return "*"
    if c < 0.55:
        return number(r)
    if c < 0.75 or deep == 0:
        s = blank(r) + ":" + blank(r)
        x = (number(r) if r.random() < 0.6 else "") + s + (number(r) if r.random() < 0.6 else "")
        return x + (s + (number(r) if r.random() < 0.8 else "") if r.random() < 0.6 else "")
    return "?" + blank(r) + either(r, deep - 1)


def segments(r, deep, single=False):
    out = ""
    for _ in range(r.choice([0, 1, 1, 2, 3])):
        c = r.random()
        if c >= 0.2 or ALL:
            out += blank(r) if r.random() < 0.3 else ""
        if single:
            out += "." + r.choice("abc") if c < 0.5 else "[" + r.choice([quoted(r, r.choice(NAMES)), str(r.randrange(3))]) + "]"
            continue
        out += ".." if c < 0.2 else ""
        if r.random() < 0.5:
            out += ("" if c < 0.2 else ".") + r.choice(["a", "b", "c", "a", "b", "c", "*", "*", "*", "*", "é", "a1", "_"])
        else:
            inner = (blank(r) + "," + blank(r)).join(selector(r, deep) for _ in range(r.choice([1, 1, 1, 2, 3])))
            out += "[" + blank(r) + inner + blank(r) + "]"
    return out


def path(r, deep, single=False):
    return r.choice("@@@$") + segments(r, deep, single)


def operand(r, deep):
    c = r.random()
    if c < 0.45:
        return path(r, deep, True)
    if c < 0.6:
        return r.choice(NUMBERS)
    if c < 0.75:
        return quoted(r, r.choice(["a", "b", "ab", "", "é", "😀x"]))
    if c < 0.82:
        return r.choice(["true", "false", "null"])
    f = r.choice(["length", "count", "value"])
    inner = operand(r, deep) if f == "length" else path(r, deep)
    return f + "(" + blank(r) + inner + blank(r) + ")"


def either(r, deep):
    def one():
        c = r.random()
        no = "!" + blank(r) if r.random() < 0.15 else ""
        if c < 0.25:
            return no + path(r, deep)
        if c < 0.35:
            return no + "(" + blank(r) + either(r, deep) + blank(r) + ")"
        if c < 0.5:
            return no + r.choice(["match", "search"]) + "(" + operand(r, 0) + blank(r) + "," + blank(r) + quoted(r, r.choice(PATTERNS)) + ")"
        o = r.choice(["==", "==", "!=", "<", "<=", ">", ">="])
        right = r.choice(NUMBERS + ['"a"', "null"]) if o in ("<=", ">", ">=") and not ALL else operand(r, deep)
        return operand(r, deep) + blank(r) + o + blank(r) + right

    out = one()
    while r.random() < 0.25:
        out += blank(r) + r.choice(["&&", "||"]) + blank(r) + one()
    return out


def question(r, plain):
    q = "$" + segments(r, 2) + r.choice(["", "", segments(r, 2)])
    if r.random() < 0.05:
        i = r.randrange(len(q) + 1)
        q = q[:i] + r.choice(list("$@.[]()?*:,'\"\\ 01a-!=<&|")) + q[i + r.randrange(2):]
    d = value(r, r.choice([1, 2, 3, 3]))
    if d in LEAVES:
        d = [d, {"a": d, "b": [d, 1]}]
    if plain:
        return q, json.dumps(d, ensure_ascii=False, separators=(",", ":"))
    return q, json.dumps(d, ensure_ascii=r.random() < 0.5, indent=r.choice([None, 1]))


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


def one(a, b):
    """Whether two answers are one."""
    return a == b or None not in (a, b) and a[:1] == b[:1] == b"[" and same(json.loads(a), json.loads(b))


def suite(program, file):
    """Each case of the suite. Two have a byte in the query that parts the questions."""
    with open(file, encoding="utf-8") as f:
        tests = [t for t in json.load(f)["tests"] if not set("\x1e\x1f") & set(t["selector"])]
    ask = lambda f: compare.ask(program, [[f, t["selector"].encode(), json.dumps(t.get("document", 0)).encode()] for t in tests])
    bad = 0
    for t, a, p in zip(tests, ask(b"query"), ask(b"paths")):
        if t.get("invalid_selector"):
            right = a == b"E"
        else:
            want = t.get("results") or [t["result"]]
            at = t.get("results_paths") or [t["result_paths"]]
            right = a[:1] == b"[" and any(same(json.loads(a), w) for w in want) and p.decode().split("\n")[:-1] in at
        if not right:
            bad += 1
            print(t["name"], t["selector"], a, p)
    print("%d cases, %d are not as the suite has them" % (len(tests), bad))


def main():
    origin, port = sys.argv[1], sys.argv[2]
    if port == "--suite":
        return suite(origin, sys.argv[3])
    r = random.Random(int(sys.argv[3]))
    count = int(sys.argv[4])
    qs = [question(r, port == "--store") for _ in range(count)]
    asked = [[b"query", q.encode(), d.encode()] for q, d in qs]
    first = compare.ask(origin, asked)
    full = lambda a: a is not None and len(a) > 2
    if port == "--store":
        seen = 0
        for q, a in zip(asked, first):
            seen += 1 if full(a) else -1
            if a is None or seen < 0 and not full(a):
                seen = max(seen, 0)
                continue
            print("|%s|%s" % (compare.escaped(compare.form(q)), compare.escaped(b"%d\n" % len(a) + a)))
        return
    second = compare.ask(port, asked)
    bad = [(q, d, a, b) for (q, d), a, b in zip(qs, first, second) if not one(a, b)]
    for q, d, a, b in sorted(bad, key=lambda x: len(x[0]) + len(x[1]))[:int(os.environ.get("SHOW", 12))]:
        print(repr(q), d, "\n   origin", a, "\n   port  ", b)
    print("%d queries, %d refused, %d with values, %d different"
          % (count, sum(a == b"E" for a in first), sum(map(full, first)), len(bad)))
    if bad:
        sys.exit(1)


main()
