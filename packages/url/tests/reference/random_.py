#!/usr/bin/env python3
"""The same random addresses for `tests/driver.bmb` and for others, the origin (src/main.rs) and Node.js (node.js): put together from the pieces that the standard names, or a test of the web
platform with a few bytes changed. And each answer read again must say itself.

Each of the others has places where it is not the standard (ORIGIN.md names them), so an answer is shown when none of them gives it.

usage: random_.py urltestdata.json DRIVER SEED COUNT REFERENCE.."""
import json
import random
import subprocess
import sys

SCHEMES = ["http:", "https:", "HTTP:", "file:", "ws:", "wss:", "ftp:", "foo:", "a+b-.1:", "mailto:", "data:", "", "", "", "1a:", "ht tp:"]
SLASHES = ["", "/", "//", "///", "\\", "\\\\", "/\\", "//", "//", "//"]
USERS = ["", "", "", "u@", "u:p@", ":@", "@", "u:@", ":p@", "a@b@", "u:p:q@", "%41/@", "ü[]|@"]
HOSTS = ["h", "example.com", "EX%41mple.com", "é.com", "", "1.2.3.4", "0x7f.1", "1.2.3.4.", "256.1", "0377.0.0.1", "4294967295", "4294967296", "1.2.3.09", "a.0x", "a.1", "1..2", "[::1]",
         "[1:2:3:4:5:6:7:8]", "[1::8]", "[0:0:1:0:0:0:0:1]", "[::ffff:1.2.3.4]", "[::1.2.3]", "[1:2]", "[::", "::1", "h%00", "h%2f", "a_b", "a b", "localhost", "LOCALHOST", "C:", "C|", "c|", "xn--a", "a^b", "a|b", "%", "a%b", "..", "a..b", "0x.0x.0", "h\t", "a<b"]
PORTS = ["", "", "", "", ":", ":80", ":443", ":0", ":65535", ":65536", ":00080", ":a", ":8 0", ":21"]
NAMES = ["", "a", ".", "..", "%2e", "%2E.", ".%2e", "%2e%2E", "...", "C:", "C|", "c|", "C:a", "a b", "é", "%41", "%zz", "a;b", "a|b", "{}", "^`", "\"<>", "'", "~$&+,=@:", "\x01", "\x7f", "  "]
TAILS = ["", "", "", "?", "?q", "?a b'\"<>`{}#", "#", "#f", "#a b\"<>`{}'", "?q#f", "?é#é", "?q?r#f#g", "?\x01"]


def main():
    path, driver, seed, count, *references = sys.argv[1:]
    rng = random.Random(int(seed))
    known = [x for x in json.load(open(path, encoding="utf-8")) if isinstance(x, dict)]

    def clean(s):
        return s.encode("utf-16", "surrogatepass").decode("utf-16", "replace")

    def host():
        k = rng.randrange(8)
        if k == 0:
            return "[" + "".join(rng.choice(["0", "0", "1", "ff", "abcd", "00ab", ":", ":", "::", ":0:0", "1.2", "255.1.0.9"]) + rng.choice(["", ":", ":"]) for _ in range(rng.randint(1, 9))).rstrip(":") + "]"
        if k == 1:
            return "[" + ":".join(rng.choice(["0", "0", "0", "1", "FFFF"]) for _ in range(8)) + "]"
        if k == 2:
            return ".".join(rng.choice(["0", "1", "255", "256", "0x1", "0XfF", "017", "08", "65535", "65536", "16777216", ""]) for _ in range(rng.randint(1, 5)))
        return rng.choice(HOSTS)

    def text():
        s = rng.choice(SCHEMES) + rng.choice(SLASHES)
        if rng.randrange(3):
            s += rng.choice(USERS) + host() + rng.choice(PORTS)
        for _ in range(rng.randrange(6)):
            s += rng.choice("///\\") + rng.choice(NAMES)
        if rng.randrange(8) == 0:
            s = rng.choice(NAMES) + s
        s += rng.choice(TAILS)
        if rng.randrange(8) == 0:
            i = rng.randrange(len(s) + 1)
            s = s[:i] + rng.choice("\t\n\r \0#?/\\:@[]%.|") + s[i:]
        return s

    def spoiled():
        x = rng.choice(known)
        s = list(clean(x["input"]))
        for _ in range(rng.randint(1, 3)):
            i = rng.randrange(len(s) + 1)
            s[i:i + rng.randrange(3)] = rng.choice([[], ["/"], [":"], ["."], ["%"], ["\\"], ["@"], ["?"], ["#"], ["["], ["]"], ["1"], ["a"], ["é"], [" "], ["|"]])
        return clean(x.get("base") or ""), "".join(s)

    cases = []
    for _ in range(int(count)):
        cases.append(spoiled() if rng.randrange(3) == 0 else (text() if rng.randrange(2) else "", text()))

    def ask(program, cases):
        data = b"".join(b.encode() + b"\xfe" + t.encode() + b"\xff" for b, t in cases)
        return subprocess.run([program], input=data, stdout=subprocess.PIPE, check=True).stdout.decode().split("\n")[:-1]

    def plain(a):
        if a.startswith("�"):
            return a[0]
        # The others do not tell no host from an empty one, and some not an empty query or fragment from none: the whole does.
        v = a.split("\t")
        return [v[0], v[1], v[2], v[3], v[4].lstrip("="), v[5], v[6], v[7] if v[7] != "?" else "", v[8] if v[8] != "#" else ""]

    ours = ask(driver, cases)
    theirs = [ask(r, cases) for r in references]
    assert all(len(ours) == len(t) == len(cases) for t in theirs)
    alone = 0
    differ = [0] * len(references)
    for i, (c, a) in enumerate(zip(cases, ours)):
        others = [plain(t[i]) for t in theirs]
        for k, b in enumerate(others):
            differ[k] += plain(a) != b
        if plain(a) not in others:
            alone += 1
            if alone <= 40:
                print(ascii(c), ascii(a.split("\t")[0]), *[ascii(t[i].split("\t")[0]) for t in theirs])
    good = [a for a in ours if not a.startswith("�")]
    again = ask(driver, [("", a.split("\t")[0]) for a in good])
    moved = [(a, b) for a, b in zip(good, again) if a != b]
    for a, b in moved[:10]:
        print("read again:", ascii(a), ascii(b))
    print(f"{len(cases)} addresses, {len(good)} good, {alone} of no other, {differ} differ, {len(moved)} say another when read again")


main()
