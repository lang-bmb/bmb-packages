#!/usr/bin/env python3
"""Asks diffy 0.4.2 (`tests/reference`) and the port (`tests/driver.bmb`) for patches of related texts.

usage: cases.py ORIGIN PORT SEED COUNT    compares the answers; each side also applies what the other makes
       cases.py ORIGIN --store SEED COUNT > ../reference.txt

A question is drawn as two texts that share most of their lines, a patch between them, and the same with a few
lines of the patch or of the old text changed, so that hunks move, no longer fit, or cannot be read.
"""
import collections
import importlib.util
import os
import random
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
SPEC = importlib.util.spec_from_file_location("compare", f"{HERE}/../../../../tools/reference/compare.py")
compare = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(compare)

WORDS = ["a", "b", "c", "", " ", "-", "+", "@@", "x y", "é", "--- a", "\\", "}", "{"]
NOTE = "\\ No newline at end of file\n"

ONE = "@@ -1,0 +1,1 @@\n+Oathbringer\n"
# Patches of the origin's own tests (`src/patch/parse.rs`), and the ends of what it reads.
OWN = [
    "--- original\n+++ modified\n" + ONE,
    '--- ori"ginal\n+++ modified\n' + ONE,
    '--- "ori\\"g\rinal"\n+++ modified\n' + ONE,
    '\\\n--- "ori\\"g\\tinal"\n+++ "mo\\0\\t\\r\\n\\\\dified"\n' + ONE,
    "+++ modified\n" + ONE,
    "--- original\n" + ONE,
    "+++ modified\n--- original\n" + ONE,
    "--- original\n--- modified\n" + ONE,
    "\n@@ -1,3 +1,4 @@\n a (id) {\n-  id\n+  my\n+  id\n }\n",
    "", "text\n", "--- a\n+++ b\n", "--- a", "--- \n" + ONE, '--- "\n' + ONE, '--- ""\n' + ONE, '--- "a\\q"\n' + ONE,
    "@@ -0,0 +1 @@ fn main() {\n+x\n" + NOTE, "@@ -1 +1 @@\n-a\n" + NOTE + "+a\n", "@@ -1 +1 @@\n-a\n" + NOTE + "-b\n",
    "@@ -1 +1 @@\n a\n" + NOTE + "+b\n", "@@ -1 +0,0 @@\n-\n" + NOTE, "@@ -1 +1 @@\n" + NOTE, "@@ -1 +1 @@\n\n",
    "@@ -1 +0,0 @@\n-a\n@@ -1 +0,0 @@\n-a\n", "@@ -1 +0,0 @@\n-a\n@@ -2 +0,0 @@\n-a\n", "@@ -1 +1 @@\n-a\n+b\n@x\n",
]


def lines(r, n):
    return [r.choice(WORDS) + "\n" for _ in range(n)]


def changed(r, old, n):
    new = list(old)
    for _ in range(n):
        k = r.randrange(len(new) + 1)
        c = r.random()
        if c < 0.4:
            new[k:k] = lines(r, r.randrange(1, 3))
        elif c < 0.8:
            del new[k : k + r.randrange(1, 4)]
        elif k < len(new):
            new[k] = r.choice(WORDS) + "\n"
    return new


def joined(r, v):
    t = "".join(v)
    return t[:-1] if t and r.random() < 0.2 else t


def spoilt(r, patch):
    """One line of the patch or one number of it, changed."""
    v = patch.splitlines(True)
    if not v:
        return patch
    k = r.randrange(len(v))
    c = r.random()
    if c < 0.2:
        del v[k]
    elif c < 0.4:
        v.insert(k, r.choice([" a\n", "-b\n", "+c\n", "\n", NOTE, "@@ -1 +1 @@\n", "--- a\tb\n", '+++ "x\\n"\n', "junk\n"]))
    elif c < 0.6:
        v[k] = r.choice(" -+@\\") + v[k][1:]
    else:
        heads = [i for i, l in enumerate(v) if l.startswith("@@ ")]
        if heads:
            i = r.choice(heads)
            at = [j for j, x in enumerate(v[i]) if x.isdigit()]
            j = r.choice(at)
            v[i] = v[i][:j] + r.choice(["0", "1", "2", "3", "7", "12", "", ","]) + v[i][j + 1 :]
    return "".join(v)


def pairs(r, n):
    found = []
    for _ in range(n):
        old = lines(r, r.randrange(0, 30))
        found.append((old, joined(r, old), joined(r, changed(r, old, r.randrange(0, 6)))))
    return found


def ask(program, name, rows):
    return compare.ask(program, [[name] + [x.encode() for x in row] for row in rows])


def text_of(answer):
    """The text in an answer `S` with its length."""
    return answer[1:].split(b"\n", 1)[1].decode() if answer[:1] == b"S" else None


def drawn(r, n, origin):
    """Questions for `read` and `apply`."""
    found = pairs(r, n)
    made = [text_of(a) for a in ask(origin, b"make", [(a, b) for _, a, b in found])]
    rows = []
    for (old, a, b), patch in zip(found, made):
        if r.random() < 0.5:
            patch = "diff --git a/x b/x\n" * r.randrange(2) + r.choice(['--- a/x\n', '--- "a\\tx"\t2027\n', "--- a b\n"]) + "+++ b/x\n" + patch.split("\n", 2)[2]
        c = r.random()
        if c < 0.3:
            patch = spoilt(r, patch)
        base = a if c < 0.6 else joined(r, changed(r, old, r.randrange(1, 4)))
        rows.append((patch, base))
    return [(p, t) for p in OWN for t in ("", "a\n", "a\na", "a\na\n")] + rows


def main():
    origin, other, seed, count = sys.argv[1], sys.argv[2], int(sys.argv[3]), int(sys.argv[4])
    r = random.Random(seed)
    rows = drawn(r, count, origin)
    if other == "--store":
        for name in (b"read", b"apply"):
            for row, answer in zip(rows, ask(origin, name, rows)):
                compare.line([name] + [x.encode() for x in row], answer)
        return
    for name in (b"read", b"apply"):
        x, y = ask(origin, name, rows), ask(other, name, rows)
        kinds = collections.Counter(a[:1].decode() for a in x)
        bad = [(len(p) + len(b), p, b, i, j) for (p, b), i, j in zip(rows, x, y) if i != j]
        print(f"{name.decode()}: {len(rows)} questions, the origin's answers {dict(kinds)}, {len(bad)} different")
        for _, p, b, i, j in sorted(bad)[:3]:
            print(f"  patch {p!r}\n  text {b!r}\n  origin {i[:200]!r}\n  port {j[:200] if j else j!r}")
    found = pairs(r, count)
    for maker, user in ((origin, other), (other, origin)):
        made = ask(maker, b"make", [(a, b) for _, a, b in found])
        none = sum(x[:1] != b"S" for x in made)
        put = ask(user, b"apply", [(text_of(x) or "", a) for x, (_, a, _) in zip(made, found)])
        bad = [(len(a), a, b, x, y) for (_, a, b), x, y in zip(found, made, put) if text_of(y) != b]
        print(f"made by {'the origin' if maker == origin else 'the port'}, applied by the other: {none} not made, {len(bad)} wrong")
        for _, a, b, x, y in sorted(bad)[:2]:
            print(f"  {a!r} to {b!r}\n  made {x[:300]!r}\n  gives {y[:200]!r}")


if __name__ == "__main__":
    main()
