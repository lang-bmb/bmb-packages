#!/usr/bin/env python3
"""The examples of GitHub's specification (spec.txt of https://github.com/github/cmark-gfm) for tables, strikes and tasks, for the letter `H` of
`tests/driver.bmb`, then texts put together from their parts and from signs, which comrak is asked for as well.

usage: github.py gfm.txt DRIVER REFERENCE SEED COUNT
       github.py gfm.txt DRIVER --store    the lines for ../github.txt"""
import random
import re
import sys

from compare import ask, plain, store

SIGNS = [
    "|", "|", "| a | b |\n", "| - | - |\n", "|:-:|--:|\n", "a | b\n", "- | -\n", "--|--\n", ":--\n", "\\|", "`", "~", "~~", "~~~", "*", "**",
    "_", "a", "foo ", "[x] ", "[ ] ", "- [ ] ", "- [x] ", "- ", "> ", "\n", "\n\n", "    ", "[a](/u|v)", "<b>", "\\", "é", ":", "-", " ",
]
# The specification writes the attributes of a box in one order in its examples and comrak, as the program of GitHub does, in the other.
BOX = [("<input checked=\"\" disabled=\"\" type=\"checkbox\">", "<input type=\"checkbox\" checked=\"\" disabled=\"\" />"),
       ("<input disabled=\"\" type=\"checkbox\">", "<input type=\"checkbox\" disabled=\"\" />")]


def examples(path):
    found = re.findall(r"^`{32} example([^\n]*)\n(.*?)^\.\n(.*?)^`{32}$", open(path, encoding="utf-8").read(), re.S | re.M)
    for kind, text, page in found:
        if kind.strip() in ("table", "strikethrough", "disabled"):
            for a, b in BOX:
                page = page.replace(a, b)
            yield text.replace("→", "\t"), page.replace("→", "\t")


def drawn(texts, rng):
    if rng.random() < 0.4:
        return "".join(rng.choice(SIGNS) for _ in range(rng.randint(1, 12)))
    s = rng.choice(texts)
    for _ in range(rng.randint(1, 3)):
        i = rng.randint(0, len(s))
        s = s[:i] + rng.choice(SIGNS) + s[min(len(s), i + rng.choice([0, 0, 1, 2])):]
    return s


def boxes(answer):
    return re.sub(r'(disabled="" />)(?: |\\n|\t)+', r"\1 ", answer)


def main():
    known = list(examples(sys.argv[1]))
    driver, texts = sys.argv[2], [t for t, _ in known]
    wrong = [ascii(t) for (t, page), a in zip(known, ask([driver], b"H", texts), strict=True) if plain(a) != page]
    print(f"{len(known)} examples, wrong: {wrong}", file=sys.stderr)
    if sys.argv[3] == "--store":
        rng = random.Random(1)
        head = "# The examples of GitHub's specification for tables, strikes and tasks, as H; then drawn texts as H, and as S, which are not trusted"
        return store(driver, head, [*("H" + t for t in texts), *(rng.choice("HS") + drawn(texts, rng) for _ in range(300))])
    reference, seed, count = sys.argv[3:]
    rng = random.Random(int(seed))
    some = [drawn(texts, rng) for _ in range(int(count))]
    mine, other = ask([driver], b"H", some), ask([reference, "github"], b"H", some)
    differ = sorted((t for t, x, y in zip(some, mine, other, strict=True) if boxes(x) != boxes(y)), key=len)
    print(f"comrak: {len(differ)} of {len(some)} differ beside white space behind a box: {[ascii(t) for t in differ[:10]]}")
    safe = ask([driver], b"S", some)
    empty = sum(x == "" != y for x, y in zip(safe, mine, strict=True))
    print(f"not trusted: {empty} pages are empty in the place of one")
    sys.exit(bool(wrong or empty))


main()
