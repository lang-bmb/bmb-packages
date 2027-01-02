"""Compares what doctext prints with what Python's zipfile and expat read.

    python3 text.py DOCTEXT FILE..
"""
import subprocess
import sys
import xml.parsers.expat as expat
import zipfile

WORD = {"holds": {"w:t"}, "hides": {"mc:Fallback", "w:pPr"}, "ends": {"w:p"},
        "gives": {"w:tab": "\t", "w:br": "\n", "w:cr": "\n", "w:noBreakHyphen": "-"}}
OPEN = {"holds": {"text:p", "text:h"}, "hides": {"text:tracked-changes", "office:annotation"},
        "ends": {"text:p", "text:h"}, "gives": {"text:tab": "\t", "text:line-break": "\n"}}


def text(data, form):
    out, open_tags = [], []

    def start(name, attributes):
        open_tags.append(name)
        if not form["hides"] & set(open_tags):
            if form is OPEN and name == "text:s":
                out.append(" " * int(attributes.get("text:c", 1)))
            out.append(form["gives"].get(name, ""))

    def end(name):
        if not form["hides"] & set(open_tags) and name in form["ends"]:
            out.append("\n")
        open_tags.pop()

    def chars(s):
        if form["holds"] & set(open_tags) and not form["hides"] & set(open_tags):
            out.append(s)

    p = expat.ParserCreate()
    p.StartElementHandler, p.EndElementHandler, p.CharacterDataHandler = start, end, chars
    p.Parse(data, True)
    return "".join(out)


def read(path):
    with zipfile.ZipFile(path) as z:
        for name in z.namelist():
            if name == "word/document.xml":
                return text(z.read(name), WORD)
            if name == "content.xml":
                return text(z.read(name), OPEN)


same = other = length = 0
for path in sys.argv[2:]:
    a = subprocess.run([sys.argv[1], path], capture_output=True)
    b = read(path)
    if b is None and a.returncode == 2 or a.returncode == 0 and a.stdout.decode() == b:
        same += 1
        length += len(a.stdout)
    else:
        other += 1
        print("differs:", path, a.returncode, a.stderr.decode()[:80])
print(f"{same} files alike with {length} bytes, {other} not")
