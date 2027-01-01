#!/usr/bin/env python3
"""The examples of the specification (https://spec.commonmark.org/0.31.2/spec.json) for `tests/driver.bmb`, then texts put together from signs,
parts of examples and both, which are asked of others as well.

usage: compare.py spec.json DRIVER REFERENCE COMMONMARK_DIR SEED COUNT
       compare.py spec.json DRIVER --store    the lines for ../cases.txt"""
import json
import os
import random
import re
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
SIGNS = [
    "*", "**", "***", "_", "__", "`", "``", "[", "]", "(", ")", "![", "](/u)", "][a]", "[a]", "[a]: /x\n", "<b>", "</b>", "<http://a.b>",
    "<a@b.c>", "&amp;", "&#65;", "\\", "\\*", "a", "b c", "foo", "é", "€", "İ", "“", "ß", "ẞ", "\n", "\n", "\n\n", "\n\n", "  \n", "- ",
    "* ", "+ ", "1. ", "2) ", "10. ", "> ", ">", "# ", "## ", "#", "```\n", "~~~\n", "    ", "  ", " ", "\t", "---\n", "===\n", "***\n",
    "<div>\n", "</div>\n", "<!-- ", "-->", "<?", "?>", "\"t\"", "'t'", "<", "!", ":", "~", "0", ".",
]
UNSAFE = [
    "(javascript:x)", "(DATA:image/png)", "<script>", "<a href=\"x\">", "<JavaScript:a>", "```js\"x\n", "(data:text)",
]

HEAD = "# The examples of CommonMark 0.31.2, 100 in a line, as h, the text, \\xff | the HTML; then drawn texts as s, which are not trusted"


def ask(command, letter, texts):
    data = b"".join(letter + t.encode() + b"\xff" for t in texts)
    return subprocess.run(command, input=data, stdout=subprocess.PIPE, check=True).stdout.decode().split("\n")[:-1]


def drawn(examples, signs, rng):
    k = rng.random()
    if k < 0.45:
        return "".join(rng.choice(signs) for _ in range(rng.randint(1, 14)))
    if k < 0.8:
        s = rng.choice(examples)
        for _ in range(rng.randint(1, 3)):
            i = rng.randint(0, len(s))
            s = s[:i] + rng.choice(signs) + s[min(len(s), i + rng.choice([0, 0, 1, 2])):]
        return s
    s = rng.choice(examples) + rng.choice(examples)
    if k < 0.9:
        return s
    p = rng.choice(["> ", "- ", "  ", "    ", "1. ", "\t"])
    return "\n".join(p + line if rng.random() < 0.8 else line for line in s.split("\n"))


def plain(answer):
    return re.sub(r"\\(.)", lambda m: "\n" if m[1] == "n" else m[1], answer)


def store(driver, head, texts):
    print(head)
    for i in range(0, len(texts), 100):
        some = texts[i:i + 100]
        data = b"".join(t.encode() + b"\xff" for t in some)
        out = subprocess.run([driver], input=data, stdout=subprocess.PIPE, check=True).stdout
        print(f"|{escaped(data)}|{escaped(out)}")


def escaped(data):
    return "".join(chr(b) if 32 <= b < 127 and b not in (92, 124) else {92: "\\\\", 10: "\\n"}.get(b, f"\\x{b:02x}") for b in data)


def main():
    spec = json.load(open(sys.argv[1], encoding="utf-8"))
    driver = sys.argv[2]
    examples = [x["markdown"] for x in spec]
    wrong = [x["example"] for x, a in zip(spec, ask([driver], b"h", examples), strict=True) if plain(a) != x["html"]]
    print(f"{len(spec)} examples, wrong: {wrong}", file=sys.stderr)
    if sys.argv[3:] == ["--store"]:
        rng = random.Random(1)
        texts = [*("h" + t for t in examples), *("s" + drawn(examples, SIGNS + UNSAFE, rng) for _ in range(600))]
        return store(driver, HEAD, texts)
    reference, module, seed, count = sys.argv[3:]
    rng = random.Random(int(seed))
    texts = [drawn(examples, SIGNS, rng) for _ in range(int(count))]
    js = ["node", os.path.join(HERE, "commonmark.mjs"), os.path.abspath(module)]
    mine, a, b, c = (ask(x, b"h", texts) for x in ([driver], js, [reference, "comrak"], [reference]))
    for name, other in (("commonmark.js", a), ("comrak", b), ("pulldown-cmark", c)):
        print(f"{name}: {sum(x != y for x, y in zip(mine, other, strict=True))} of {len(texts)} differ")
    both = [t for t, x, y, z in zip(texts, mine, a, b) if y == z != x]
    alone = [t for t, x, y, z, w in zip(texts, mine, a, b, c) if x not in (y, z, w)]
    print(f"where commonmark.js and comrak agree, {len(both)} differ; alone with its answer: {[ascii(t) for t in alone]}")
    texts = [drawn(examples, SIGNS + UNSAFE, rng) for _ in range(int(count))]
    safe, mine = ask([driver], b"s", texts), ask([driver], b"h", texts)
    empty = sum(x == "" != y for x, y in zip(safe, mine, strict=True))
    print(f"not trusted: {sum(x != y for x, y in zip(safe, mine))} of {len(texts)} differ from the page of a trusted text, {empty} are empty in its place")
    sys.exit(bool(wrong or both or empty))


if __name__ == "__main__":
    main()
