"""Makes the cases, from those of `commonmark` and the HTML that stands there for each.

    C="../../../commonmark/tests/cases.txt ../../../commonmark/tests/github.txt"
    python3 cases.py $C > ../cases.txt
    python3 cases.py --program MD2DOCX $C > ../xml.txt

The first gives the text of the HTML, without white space, because HTML does not say where a paragraph has one. Examples with
HTML of their own are left out. The second runs the program on each text, reads the file with Python's zipfile and ElementTree,
and holds it against the HTML: each paragraph with its style, list, number, depth and side, and each letter with what it is
(bold, slanted, struck out, code, link). Of every sixth file that is the same it writes the XML as a case.
"""
import html
import os
import re
import subprocess
import sys
import tempfile
import xml.etree.ElementTree as tree
import zipfile
from html.parser import HTMLParser

W = "{http://schemas.openxmlformats.org/wordprocessingml/2006/main}"


def raw(s):
    """The bytes that a field of a case stands for."""
    b, out, i = s.encode(), bytearray(), 0
    while i < len(b):
        if b[i] != 92:
            out.append(b[i])
            i += 1
        elif b[i + 1] == 120:
            out.append(int(b[i + 2:i + 4], 16))
            i += 4
        else:
            out.append({110: 10, 92: 92, 114: 13, 116: 9}[b[i + 1]])
            i += 2
    return bytes(out)


def field(b):
    return "".join(chr(c) if 32 <= c < 127 and c not in b"\\|" else f"\\x{c:02x}" for c in b)


def plain(h):
    """The text of the HTML: a box for each task, the description for each image."""
    h = h.replace('<input type="checkbox" disabled="" />', "☐").replace('<input type="checkbox" checked="" disabled="" />', "☒")
    h = re.sub(r'<img [^>]*?alt="([^"]*)"[^>]*>', r"\1", h)
    return "".join(html.unescape(re.sub(r"</?[a-z][^>]*>", "", h)).split())


def docx(program, text):
    with tempfile.TemporaryDirectory() as d:
        with open(f"{d}/a.md", "wb") as f:
            f.write(text)
        subprocess.run([program, f"{d}/a.md", f"{d}/a.docx"], check=True)
        z = zipfile.ZipFile(f"{d}/a.docx")
        parts = {n: z.read(n) for n in z.namelist()}
        for p in parts.values():
            tree.fromstring(p)
        return parts


INLINE = {"em": "i", "strong": "b", "del": "s", "code": "c", "a": "l"}


class Shape(HTMLParser):
    """The paragraphs of HTML: style, list, depth, side, and the letters with their kind."""

    def __init__(self):
        super().__init__(convert_charrefs=True)
        self.out, self.now, self.lists, self.quotes = [], None, [], 0
        self.first, self.kinds, self.pre, self.head, self.box = False, [], False, False, ""

    def begin(self, style="", side="", number=True):
        self.end()
        q = "Quote" if self.quotes else ""
        num = None
        if self.first and self.lists and number:
            tag, start = self.lists[-1]
            num = (min(len(self.lists), 9) - 1, tag, start if tag == "ol" else 1)
            self.first = False
        depth = 0 if self.head is not None and side is None else min(len(self.lists) + self.quotes, 16)
        self.now = [style or q, num, depth, side or "", [(c, "") for c in self.box]]
        self.box = ""

    def end(self):
        if self.now:
            self.out.append(self.now)
        self.now = None

    def lone(self):
        if self.first or self.box:
            self.begin()
            self.end()

    def handle_starttag(self, t, a):
        a = dict(a)
        if t == "p":
            self.begin()
        elif re.fullmatch("h[1-6]", t):
            self.begin("Heading" + t[1])
        elif t in ("ul", "ol"):
            self.end()
            self.lone()
            self.lists.append((t, int(a.get("start", 1))))
        elif t == "li":
            self.end()
            self.first = True
        elif t == "blockquote":
            self.end()
            self.lone()
            self.quotes += 1
        elif t == "pre":
            self.end()
            self.lone()
            self.begin("Code")
            self.pre = True
        elif t == "hr":
            self.end()
            self.lone()
            self.begin("Rule")
            self.end()
        elif t == "table":
            self.end()
            self.lone()
            self.cell = (self.lists, self.quotes)
            self.lists, self.quotes = [], 0
        elif t in ("th", "td"):
            self.head = t == "th"
            self.begin("", {"left": ""}.get(a.get("align"), a.get("align") or ""))
            if self.head:
                self.kinds.append("b")
        elif t == "input":
            self.box = "☒" if "checked" in a else "☐"
        elif t == "img":
            self.letters(a.get("alt", ""), "l" if a.get("src") else "")
        elif t in INLINE and not (t == "code" and self.pre):
            self.kinds.append(INLINE[t] if t != "a" or a.get("href") and a["href"][0] != "#" else "")

    def handle_endtag(self, t):
        if t == "p" or re.fullmatch("h[1-6]", t):
            self.end()
        elif t in ("ul", "ol"):
            self.end()
            self.lists.pop()
        elif t == "li":
            self.end()
            self.lone()
            self.first = False
        elif t == "blockquote":
            self.end()
            self.quotes -= 1
        elif t == "pre":
            self.end()
            self.pre = False
        elif t in ("th", "td"):
            if t == "th":
                self.kinds.pop()
            self.end()
        elif t == "table":
            self.out.append(["", None, 0, "", []])
            self.lists, self.quotes = self.cell
        elif t in INLINE and not (t == "code" and self.pre):
            self.kinds.pop()

    def letters(self, s, more):
        if self.now is None:
            if not s.strip():
                return
            self.begin()
        k = "".join(sorted(set("".join(self.kinds) + more)))
        if "c" in k:
            k = k.replace("l", "")
        self.now[4] += [(c, k) for c in s if not c.isspace()]

    def handle_data(self, s):
        self.letters(s, "")


def of_html(h):
    p = Shape()
    p.feed(h)
    p.close()
    p.end()
    return p.out


def of_docx(document, numbering, w):
    starts = {}
    for n in numbering.iter(w + "num"):
        v = n.find(f"{w}lvlOverride/{w}startOverride")
        o = n.find(f"{w}lvlOverride")
        starts[n.get(w + "numId")] = ("ol", int(v.get(w + "val")), int(o.get(w + "ilvl"))) if v is not None else ("ul", 1, None)
    out = []
    for p in document.iter(w + "p"):
        def val(path, name="val"):
            e = p.find("/".join(w + x for x in ["pPr", *path.split("/")]))
            return None if e is None else e.get(w + name)
        num = None
        if val("numPr/numId"):
            tag, start, at = starts[val("numPr/numId")]
            num = (int(val("numPr/ilvl")), tag, start)
            assert at is None or at == num[0], (at, num)
        runs = []
        for r in p.iter(w + "r"):
            q = r.find(w + "rPr")
            k = set()
            if q is not None:
                k = {x for x, t in (("b", "b"), ("i", "i"), ("s", "strike")) if q.find(w + t) is not None}
                s = q.find(w + "rStyle")
                if s is not None:
                    k.add({"CodeWord": "c", "Hyperlink": "l"}[s.get(w + "val")])
            runs += [(c, "".join(sorted(k))) for t in r.iter(w + "t") for c in t.text or "" if not c.isspace()]
        out.append([val("pStyle") or "", num, int(val("ind", "left") or 0) // 720, val("jc") or "", runs])
    return out


# What the HTML does not show: signs that XML does not have, lists and quotes deeper than a word processor goes, addresses that run.
MORE = [
    b"a\x01b\x0c&#x1f;c \xef\xbf\xbe \xef\xbf\xbf \xef\xbf\xbd \xef\xbe\xbf \xc3\xbf \xef\xbb\xbf.",
    b"\n".join(b"  " * i + b"- " + bytes([97 + i]) for i in range(18)),
    b"> " * 20 + b"deep\n",
    b"\n".join(b"   " * i + b"%d. n" % (i + 3) for i in range(11)),
    b"x <b>y</b> <!-- z -->\n",
    b"[a](javascript:x) [b](#c) [d]() ![e](javascript:y) [![f](g)](h) [i *j*](k)\n",
    b"***a** b* ~~c **d** e~~ ~f~ __g__h `i`\n\n###### six\n\n7. ## two\n",
    b"```rust\n\n  a\n\tb\n\n```\n\n    c\n\n    d\n\n***\n<div>\n<p>\n</div>\n",
]


def main():
    program = sys.argv[2] if sys.argv[1] == "--program" else None
    asked = same = 0
    for name in sys.argv[3 if program else 1:]:
        for line in open(name, encoding="utf-8"):
            if line.startswith("#"):
                continue
            f = line.rstrip("\n").split("|")
            for text, answer in zip(raw(f[1]).split(b"\xff"), raw(f[2]).decode().split("\n")):
                answer = answer.replace("\\\\", "\0").replace("\\n", "\n").replace("\0", "\\")
                rest = re.sub(r"</?(p|h[1-6]|em|strong|del|code|pre|a|img|ul|ol|li|br|hr|blockquote|table|thead|tbody|tr|th|td|input)\b[^>]*>", "", answer)
                if text[:1] not in b"hH" or "<" in rest or re.search(rb"<[a-zA-Z/!?]", re.sub(rb"<[a-zA-Z.+-]+:[^>]*>|<[^> ]+@[^> ]+>", b"", text)):
                    continue
                if not program:
                    print(f"|{field(text[1:])}|{field(plain(answer).encode())}")
                    continue
                parts = docx(program, text[1:])
                got, want = of_docx(tree.fromstring(parts["word/document.xml"]), tree.fromstring(parts["word/numbering.xml"]), W), of_html(answer)
                if "<img" in answer:
                    # HTML has no emphasis in the description of an image.
                    got, want = ([[*p[:4], [(c, k.strip("bis")) for c, k in p[4]]] for p in v] for v in (got, want))
                asked += 1
                if got != want:
                    print(text, got, want, sep="\n    ", file=sys.stderr)
                    continue
                same += 1
                if same % 6 == 0:
                    print(f"xml|{field(text[1:])}|{field(parts['word/document.xml'])}")
    if program:
        for text in MORE:
            print(f"xml|{field(text)}|{field(docx(program, text)['word/document.xml'])}")
        print(f"{same} of {asked} are the same", file=sys.stderr)


if __name__ == "__main__":
    main()
