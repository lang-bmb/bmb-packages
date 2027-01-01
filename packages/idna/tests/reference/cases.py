#!/usr/bin/env python3
"""Unicode's own tests (IdnaTestV2.txt) for `tests/driver.bmb`: with all rules, and with the least, where the codes of the rules that are
not asked for (V2 and V3, U1, A4) count as none. X4_2, an empty label in the form for a reader, is no error here.

usage: cases.py IdnaTestV2.txt DRIVER [--store]    with --store the lines for ../cases.txt"""
import re
import subprocess
import sys

# Names of this package, with all their forms the name itself: what only looks like the prefix of Punycode.
OWN = [(n, n, set(), n, set()) for n in ("xna-abc", "xn-abc", "x-n-a", "an-xn-b")]

OPTIONAL = {"V2", "V3", "U1", "A4_1", "A4_2"}


def field(x):
    return "" if x == '""' else re.sub(r"\\u([0-9A-F]{4})|\\x\{([0-9A-F]+)\}", lambda m: chr(int(m[1] or m[2], 16)), x)


def rows(path):
    """(source, to Unicode, its errors, to ASCII, its errors)"""
    for line in open(path, encoding="utf-8"):
        line = line.split("#")[0].strip()
        if not line:
            continue
        f = [x.strip() for x in line.split(";")]
        source = field(f[0])
        reader = field(f[1]) if f[1] else source
        wrong = set(re.findall(r"\w+", f[2]))
        name = field(f[3]) if f[3] else reader
        wrong_name = set(re.findall(r"\w+", f[4])) if f[4] else wrong
        if any(0xD800 <= ord(c) < 0xE000 or c == "\n" for c in source):
            continue
        yield source, reader, wrong, name, wrong_name


def main():
    tests = OWN + list(rows(sys.argv[1]))
    bad = 0
    for what, left in (("s", {"X4_2"}), ("l", OPTIONAL | {"X4_2"})):
        out = subprocess.run([sys.argv[2]], input="".join(what + t[0] + "\n" for t in tests).encode(), capture_output=True, check=True).stdout.decode().split("\n")
        assert len(out) == len(tests) + 1, len(out)
        for (source, reader, wrong, name, wrong_name), got in zip(tests, out, strict=False):
            a, u = got.split("\t")
            # The file says nothing of a name that is refused for a rule that is not asked for, but that it has no other error.
            for g, w, e in ((a, name, wrong_name), (u, reader, wrong)):
                ok = g.startswith("\ufffd") if e - left else g == w
                if not ok:
                    bad += 1
                    if bad < 20:
                        print(what, ascii(source), "here:", ascii(g), "wanted:", ascii(w), sorted(e))
    if sys.argv[3:] == ["--store"] and not bad:
        return store(tests, sys.argv[2])
    print("%d names, %d answers that differ" % (len(tests), bad))
    sys.exit(bad > 0)


def text(s):
    return "".join({"\\": "\\\\", "|": "\\x7c"}.get(c, c if 32 <= ord(c) < 127 else "".join("\\x%02x" % b for b in c.encode())) for c in s)


def store(tests, driver):
    """Every 8th name, its answers checked above; the letters of the reasons are those of the driver"""
    names = [what + t[0] + "\n" for what in "sl" for t in tests[:120] + tests[120::8]]
    out = subprocess.run([driver], input="".join(names).encode(), capture_output=True, check=True).stdout.decode().split("\n")[:-1]
    print("# Names of Unicode's IdnaTestV2.txt (18.0.0): all rules (s), then the least (l) | the ASCII form, a tab, the form for a reader, or U+FFFD and the letter of a reason")
    for i in range(0, len(names), 40):
        print("|%s|%s" % ("".join(map(text, names[i:i + 40])).replace("\\x0a", "\\n"), "".join(text(o) + "\\n" for o in out[i:i + 40])))


main()
