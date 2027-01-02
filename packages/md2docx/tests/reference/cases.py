"""Makes cases.txt: the texts of the cases of `commonmark` and the text of the HTML that stands there for each.

    python3 cases.py ../../../commonmark/tests/cases.txt ../../../commonmark/tests/github.txt > ../cases.txt
    python3 cases.py --program MD2DOCX CASES..

White space is left out of the texts, because HTML does not say where a paragraph has one. Examples with HTML of their own are
left out. With --program the program writes each text as a file, whose parts are read with Python's zipfile and ElementTree.
"""
import html
import os
import re
import subprocess
import sys
import tempfile
import xml.etree.ElementTree as tree
import zipfile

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
        parts = {n: tree.fromstring(z.read(n)) for n in z.namelist()}
        return "".join("".join(e.text or "" for e in parts["word/document.xml"].iter(W + "t")).split())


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
                want = plain(answer)
                if program:
                    asked += 1
                    same += docx(program, text[1:]) == want
                else:
                    print(f"|{field(text[1:])}|{field(want.encode())}")
    if program:
        print(f"{same} of {asked} are the same", file=sys.stderr)


main()
