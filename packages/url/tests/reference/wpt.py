#!/usr/bin/env python3
"""The tests of the web platform (urltestdata.json) for `tests/driver.bmb`: what each says of the whole and of the parts against the answer.

Some tests of the file that comes with the crate refuse an ASCII host for a label whose Punycode says nothing (`xn--`). The standard of today
takes every ASCII host as it is; those are counted apart.

usage: wpt.py urltestdata.json DRIVER [--store]    with --store the lines for ../cases.txt"""
import json
import subprocess
import sys


# A test of this package: `!` stands next to the space, and is not cut off.
OWN = {"base": "http://a/", "input": "!b!", "href": "http://a/!b!", "protocol": "http:", "username": "", "password": "", "host": "a", "hostname": "a", "port": "", "pathname": "/!b!", "search": "", "hash": ""}


def clean(s):
    return s.encode("utf-16", "surrogatepass").decode("utf-16", "replace")


def pairs(path):
    for x in [OWN, *json.load(open(path, encoding="utf-8"))]:
        if isinstance(x, dict):
            yield clean(x.get("base") or ""), clean(x["input"]), x


def ask(driver, cases):
    data = b"".join(b.encode() + b"\xfe" + t.encode() + b"\xff" for b, t in cases)
    return subprocess.run([driver], input=data, stdout=subprocess.PIPE, check=True).stdout.decode().split("\n")[:-1]


def main():
    path, driver = sys.argv[1:3]
    cases = list(pairs(path))
    answers = ask(driver, [c[:2] for c in cases])
    assert len(answers) == len(cases)
    bad = older = 0
    for (base, text, x), a in zip(cases, answers):
        if x.get("failure"):
            ok = a.startswith("�")
            if not ok and text.isascii() and "xn--" in a.split("\t")[4]:
                older += 1
                ok = True
        elif a.startswith("�"):
            ok = False
        else:
            href, scheme, name, password, host, port, path_, query, fragment = a.split("\t")
            host = host[1:]
            want = [x["href"], x["protocol"], x["username"], x["password"], x["hostname"], x["port"], x["pathname"], x["search"], x["hash"], x["host"]]
            got = [href, scheme + ":", name, password, host, port, path_, query if query != "?" else "", fragment if fragment != "#" else "", host + (":" + port if port else "")]
            ok = want == got
        if not ok:
            bad += 1
            print(repr(base), repr(text), x.get("href"), repr(a))
    if sys.argv[3:] == ["--store"] and not bad:
        return store(cases, answers)
    print(f"{len(cases)} tests, {bad} differ, {older} of an older standard")
    sys.exit(bad > 0)


def store(cases, answers):
    print("# The tests of the web platform for addresses: a base, \\xfe, a text, \\xff | the address and its parts, or U+FFFD and the letter of a reason")
    for i in range(0, len(cases), 40):
        asked = "".join(escaped(b) + "\\xfe" + escaped(t) + "\\xff" for b, t, _ in cases[i:i + 40])
        print("|%s|%s" % (asked, "".join(escaped(a) + "\\n" for a in answers[i:i + 40])))


def escaped(s):
    return "".join({"\\": "\\\\", "|": "\\x7c"}.get(c, c if 32 <= ord(c) < 127 else "".join("\\x%02x" % b for b in c.encode())) for c in s)


main()
