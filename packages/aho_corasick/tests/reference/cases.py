r"""Writes tests/reference.txt: the origin's own cases, read from its src/tests.rs, and cases drawn at random, each answered by the origin.

    python3 cases.py ORIGIN/src/tests.rs PROGRAM > ../reference.txt

Two bytes of the origin's cases, \x00 and \x01, cannot be written in the file, so the cases with them are left out.
A case with an empty text under the two leftmost kinds is left out of what is drawn at random: see ORIGIN.md.
"""
import random
import re
import subprocess
import sys

KINDS = {
    "s": ["BASICS", "NON_OVERLAPPING", "STANDARD", "REGRESSION"],
    "f": ["BASICS", "NON_OVERLAPPING", "LEFTMOST", "LEFTMOST_FIRST", "REGRESSION"],
    "l": ["BASICS", "NON_OVERLAPPING", "LEFTMOST", "LEFTMOST_LONGEST", "REGRESSION"],
}
STR = r'"((?:[^"\\]|\\.)*)"'
CASE = re.compile(r"t!\(\s*(\w+),\s*&\[(.*?)\],\s*" + STR + r",\s*&\[(.*?)\]\s*,?\s*\)", re.S)


def table(source, name):
    start = source.index("const %s: &'static [SearchTest]" % name)
    part = re.sub(r"^\s*//.*$", "", source[start : source.index("\n];", start)], flags=re.M)
    found = CASE.findall(part)
    assert len(found) == len(re.findall(r"\bt!\(", part)), name
    for _, texts, searched, matches in found:
        yield re.findall(STR, texts), searched, "".join("%s %s %s;" % m for m in re.findall(r"\((\d+),\s*(\d+),\s*(\d+)\)", matches))


def line(kind, texts, searched):
    made = kind + "".join("," + t for t in texts) + ":" + searched
    assert not re.search(r"[\\|\n]", made) and not re.search("[,:]", "".join(texts)), made
    return made


def drawn(r):
    letters = r.choice(["ab", "abc", "abcdef", "ab 가나각"])
    word = lambda n: "".join(r.choice(letters) for _ in range(n))
    kind = r.choice("sfl")
    texts = [word(r.choice([0, 1, 1, 2, 2, 3, 4, 6, 9])) for _ in range(r.choice([0, 1, 2, 3, 4, 5, 8, 20]))]
    if kind != "s" or "가" in letters:
        texts = [t for t in texts if t]
    searched = "".join(r.choice(texts) if texts and r.random() < 0.4 else word(r.randrange(4)) for _ in range(r.randrange(25)))
    return line(kind, texts, searched)


def main():
    source = open(sys.argv[1], encoding="utf-8").read()
    own = [(line(k, t, s), m) for k, names in KINDS.items() for n in names for t, s, m in table(source, n) if "\\" not in s]
    r = random.Random(1)
    lines = [l for l, _ in own] + [drawn(r) for _ in range(1000)]
    said = subprocess.run([sys.argv[2]], input="\n".join(lines).encode() + b"\n", capture_output=True, check=True).stdout.decode().split("\n")
    assert len(said) == len(lines) + 1
    assert all(a.split("=")[0] == m for a, (_, m) in zip(said, own))
    for l, a in zip(lines, said):
        print("|%s\\n|%s\\n" % (l, a))


main()
