#!/usr/bin/env python3
"""Asks the origin and the port the same questions, drawn at random from a seed.

usage: compare.py FUNCTIONS.json ORIGIN PORT [SEED [COUNT]]    compares the two programs
       compare.py FUNCTIONS.json ORIGIN --store [SEED [COUNT]]    writes the origin's answers as cases, `|stdin|stdout`

FUNCTIONS.json is what `rust2bmb --reference` wrote beside the two programs, and may be edited: "functions"
holds `[NAME, [KIND..]]` for each function that is asked, "seeds" the texts that arguments are made of, and
"limit", if there, the most characters of a text. A question that the two answer differently is made smaller
before it is shown. README.md has the form of questions and answers."""
import json
import random
import subprocess
import sys

PLAIN = list("abzAZ019 -_.,:;/\\\"'%&=+?#@!()[]{}<>\n\t\0~") + ["\x7f", "é", "ß", "한", "\u0301", "\u2028", "\uffff", "😀", "\U0010ffff"]
BITS = {"u8": (0, 8), "u16": (0, 16), "u32": (0, 32), "u64": (0, 64), "usize": (0, 64), "i8": (1, 7), "i16": (1, 15), "i32": (1, 31), "i64": (1, 63), "isize": (1, 63)}


def text(r, seeds, limit):
    """A seed, a part of one or two together, changed in a few places; or characters drawn alone."""
    if not seeds or r.random() < 0.2:
        return "".join(r.choice(PLAIN) for _ in range(r.randrange(min(limit, 12) + 1)))
    s = r.choice(seeds)
    if r.random() < 0.3:
        t = r.choice(seeds)
        s = s[:r.randrange(len(s) + 1)] + t[r.randrange(len(t) + 1):]
    s = list(s)
    for _ in range(r.choice([0, 0, 1, 1, 2, 4])):
        i, how = r.randrange(len(s) + 1), r.randrange(4)
        c = r.choice(PLAIN) if r.random() < 0.5 else r.choice(r.choice(seeds))
        s[i:i + (how > 0)] = [] if how == 1 else [c] if how < 3 else [c, c]
    return "".join(s)[:limit]


def drawn(r, kind, seeds, limit):
    if kind == "text":
        return text(r, seeds, limit).encode()
    if kind == "bytes":
        b = bytearray(text(r, seeds, limit).encode())
        for _ in range(r.choice([0, 0, 0, 1, 3])):
            b.insert(r.randrange(len(b) + 1), r.randrange(256))
        return bytes(c for c in b if c not in (30, 31))
    if kind == "bool":
        return b"1" if r.random() < 0.5 else b"0"
    if kind == "char":
        c = r.choice(PLAIN) if r.random() < 0.7 else chr(r.choice([r.randrange(0xD800), r.randrange(0xE000, 0x110000)]))
        return str(ord(c)).encode()
    low, n = BITS[kind]
    x = r.choice([r.randrange(4), r.randrange(300), 1 << r.randrange(n), (1 << r.randrange(1, n + 1)) - 1, r.randrange(1 << n)])
    return str(max(-x - r.randrange(2), -(1 << n)) if low and r.random() < 0.5 else min(x, (1 << n) - 1)).encode()


def form(q):
    return b"".join(x + b"\x1f" for x in q) + b"\x1e"


def ask(program, qs):
    """The answers, and None for the question that the program died on and the ones after it."""
    p = subprocess.run([program], input=b"".join(map(form, qs)), stdout=subprocess.PIPE, stderr=subprocess.DEVNULL)
    out, i = [], 0
    while len(out) < len(qs):
        j = p.stdout.find(b"\n", i)
        if j < 0 or j + 1 + int(p.stdout[i:j]) > len(p.stdout):
            break
        n = int(p.stdout[i:j])
        out.append(p.stdout[j + 1:j + 1 + n])
        i = j + 1 + n
    return out + [None] * (len(qs) - len(out))


def same(a, b):
    """Two answers are the same when they are equal, or both programs stop."""
    return a == b or a in (None, b"P") and b in (None, b"P")


def smaller(q, differs):
    """Takes away what is not needed for the two to differ."""
    for k in range(1, len(q)):
        n = len(q[k])
        while n:
            i = 0
            while i < len(q[k]):
                t = q[:k] + [q[k][:i] + q[k][i + n:]] + q[k + 1:]
                if differs(t):
                    q = t
                else:
                    i += n
            n //= 2
    return q


def escaped(b):
    return "".join("\\\\" if c == 92 else "\\n" if c == 10 else chr(c) if 32 <= c < 127 and c not in (35, 124) else "\\x%02x" % c for c in b)


def line(q, a):
    """One stored case: the question, and the answer as both programs write it."""
    print("|%s|%s" % (escaped(form(q)), escaped(b"%d\n" % len(a) + a)))


def equal(a, b):
    """Whether two values that `json` read are one: numbers by their value, and a number is not a `bool`."""
    if isinstance(a, bool) or isinstance(b, bool):
        return a is b
    if isinstance(a, (int, float)) and isinstance(b, (int, float)):
        return a == b
    if type(a) is not type(b):
        return False
    if isinstance(a, list):
        return len(a) == len(b) and all(map(equal, a, b))
    if isinstance(a, dict):
        return a.keys() == b.keys() and all(equal(a[k], b[k]) for k in a)
    return a == b


def same_json(a, b):
    """Two answers are the same when they are equal, or JSON texts of one value."""
    try:
        return same(a, b) or None not in (a, b) and equal(json.loads(a), json.loads(b))
    except ValueError:
        return False


def value(a):
    """Whether an answer is more than that there is none."""
    return a is not None and a[:1] not in (b"N", b"E", b"P", b"!")


def compare(origin, port, qs, one=same, full=value, fine=lambda q: True):
    """Asks both, shows four of the questions that they answer differently, each made smaller as far as it is `fine`,
    and ends the program with 1 when there is one. `one` says whether two answers are the same, `full` which count."""
    want = ask(origin, qs)
    if None in want:
        sys.exit("the origin stopped at %r" % qs[want.index(None)])
    got = []
    while len(got) < len(qs):  # a question that the port stops at is counted, and the rest asked again
        a = ask(port, qs[len(got):])
        k = a.index(None) + 1 if None in a else len(a)
        got += a[:k]
    bad = {}
    for q, a, b in zip(qs, want, got):
        if not one(a, b):
            bad.setdefault(q[0].decode(), []).append(q)
    for n, l in bad.items():
        print("%s: %d different" % (n, len(l)))
        for q in sorted(l, key=lambda q: sum(map(len, q)))[:4]:
            q = smaller(q, lambda t: fine(t) and not one(ask(origin, [t])[0], ask(port, [t])[0]))
            print("  ", q[1:], "origin", ask(origin, [q])[0], "port", ask(port, [q])[0])
    print("%d questions of %d functions, %d answered with a value, %d different"
          % (len(qs), len({q[0] for q in qs}), sum(map(full, want)), sum(map(len, bad.values()))))
    if bad:
        sys.exit(1)


def store(origin, qs, full=value, form=lambda q, a: (q, a)):
    """Writes what the origin answers as cases: all with a value, and no more of the others than of those. `form` makes
    the question and the answer that are stored."""
    more = 0
    for q, a in zip(qs, ask(origin, qs)):
        if a is None or not full(a) and not more:
            continue
        more += 1 if full(a) else -1
        line(*form(q, a))


def main():
    with open(sys.argv[1], encoding="utf-8") as f:
        spec = json.load(f)
    keep = sys.argv[3] == "--store"
    seed = int(sys.argv[4]) if len(sys.argv) > 4 else 1
    count = int(sys.argv[5]) if len(sys.argv) > 5 else 400 if keep else 20000
    r, seeds, limit = random.Random(seed), [s for s in spec["seeds"] if s and not {"\x1e", "\x1f"} & set(s)], spec.get("limit", 200)
    kinds = dict(spec["functions"])
    qs = [[n.encode(), *(s.encode() for _ in k)] for n, k in kinds.items() if set(k) <= {"text", "bytes"} for s in seeds] if keep else []
    while len(qs) < count:
        n = r.choice(list(kinds))
        qs.append([n.encode()] + [drawn(r, k, seeds, limit) for k in kinds[n]])
    if keep:
        want = ask(sys.argv[2], qs)
        if None in want:
            sys.exit("the origin stopped at %r" % qs[want.index(None)])
        print("# Written by tools/reference/compare.py from tests/reference/functions.json: a question | what the origin answers")
        for q, a in zip(qs, want):
            if a != b"P":
                line(q, a)
        return
    fine = lambda t: not (kinds[t[0].decode()] and any(k == "text" and not valid(x) or k not in ("text", "bytes") and not x for k, x in zip(kinds[t[0].decode()], t[1:])))
    compare(sys.argv[2], sys.argv[3], qs, fine=fine)


def valid(x):
    try:
        x.decode()
        return True
    except UnicodeDecodeError:
        return False


if __name__ == "__main__":
    main()
