"""Writes tests/cases.txt: the tests of the origin.

    python3 cases.py TESTDATA > ../cases.txt

TESTDATA is the directory `testdata` of https://github.com/rust-lang/regex, which
the crate `regex` carries (here of 1.13.2). The tests left out are those that
the origin's own runner (`tests/string.rs`) leaves out, those with a limit on
the number of matches, and those that say that a pattern is none (the words for
that are in reference.txt).
"""
import pathlib
import re
import sys
import tomllib

NAMES = """anchored bytes crazy crlf earliest empty expensive flags iter leftmost-all misc multiline
no-unicode overlapping regression set substring unicode utf8 word-boundary word-boundary-special
fowler/basic fowler/nullsubexpr fowler/repetition regex-lite""".split()


def esc(data):
    out = ""
    for c in data:
        if c == 92:
            out += "\\\\"
        elif 32 <= c < 127 and c != 124:
            out += chr(c)
        else:
            out += f"\\x{c:02x}"
    return out


def unescape(text):
    """The escapes of a haystack marked `unescape`; bytes."""
    words = {"n": 10, "r": 13, "t": 9, "0": 0, "\\": 92}
    out = bytearray()
    for part in re.findall(r"\\x[0-9A-Fa-f]{2}|\\.|[^\\]+", text, re.S):
        if part.startswith("\\x"):
            out.append(int(part[2:], 16))
        elif part.startswith("\\"):
            out.append(words[part[1]])
        else:
            out += part.encode()
    return bytes(out)


def spans(matches):
    for m in matches:
        if isinstance(m, dict):
            m = m["span"] if "span" in m else m["spans"][0]
        yield m[0] if isinstance(m[0], list) else m


def groups(matches):
    """A line for each match with its groups; none when the test does not say what the groups are."""
    out = ""
    for m in matches:
        if isinstance(m, dict):
            m = m.get("spans", [])
        if not m or not isinstance(m[0], list):
            return ""
        out += " ".join(f"{g[0]}-{g[1]}" if g else "_" for g in m) + "\\n"
    return out


def chosen(name, t, pattern, hay):
    if isinstance(t["regex"], list) and len(t["regex"]) != 1:
        return False
    if t.get("compiles") is False or "match-limit" in t:
        return False
    if name == "regex-lite":
        return True
    ascii_hay = hay.isascii()
    if "\\p" in pattern or "\\P" in pattern:
        return False
    if not ascii_hay and re.search(r"\\[dDsSwWbB]", pattern):
        return False
    if t.get("search-kind", "leftmost") != "leftmost" or t.get("match-kind", "leftmost-first") != "leftmost-first":
        return False
    if t.get("anchored") or "bounds" in t or t.get("utf8") is False:
        return False
    return not (t.get("case-insensitive") and not (pattern.isascii() and ascii_hay))


def main():
    root = pathlib.Path(sys.argv[1])
    print("# The tests of the origin, written by tests/reference/cases.py: a pattern, \\x01, a text | the places of the matches, and with groups those of the groups of each")
    for name in NAMES:
        for t in tomllib.loads((root / f"{name}.toml").read_text())["test"]:
            pattern = t["regex"][0] if isinstance(t["regex"], list) and t["regex"] else t["regex"]
            hay = unescape(t["haystack"]) if t.get("unescape") else t["haystack"].encode()
            if not chosen(name, t, pattern, hay):
                continue
            if t.get("case-insensitive"):
                pattern = "(?i)" + pattern
            want = "".join(f"{a}-{b}\\n" for a, b in spans(t["matches"]))
            print(f"# {name}/{t['name']}")
            print(f"find|{esc(pattern.encode() + bytes([1]) + hay)}|{want}")
            if groups(t["matches"]):
                print(f"groups|{esc(pattern.encode() + bytes([1]) + hay)}|{groups(t['matches'])}")


main()
