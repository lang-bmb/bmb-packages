"""Makes the cases, and holds the program against other readers of Markdown and of .docx files.

    python3 cases.py DOCX2MD MD2DOCX PANDOC SPEC.json [COUNT] > ../cases.txt

SPEC.json has the examples of CommonMark 0.31.2, https://spec.commonmark.org/0.31.2/spec.json.

1. Each example is written as a .docx file by `md2docx`, read by `docx2md`, and written by `md2docx` again. Both files must have
   the same paragraphs: style, list, number, depth, side, and each letter with what it is.
2. COUNT documents (2,000) are drawn whose paragraphs are runs of letters that Markdown has a meaning for, each run bold,
   slanted, struck out or a link as it falls. Pandoc reads the Markdown, and must find the same letters looking the same.

What differs is told on the error output. The cases are the XML of some of these documents with the Markdown of the program.
"""
import json
import os
import random
import subprocess
import sys
import tempfile
import xml.etree.ElementTree as tree
import zipfile
from concurrent.futures import ThreadPoolExecutor
from html.parser import HTMLParser
from xml.sax.saxutils import escape

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../../md2docx/tests/reference"))
from cases import W, field, of_docx  # noqa: E402

MAIN = "http://schemas.openxmlformats.org/wordprocessingml/2006/main"
OFFICE = "http://schemas.openxmlformats.org/officeDocument/2006/relationships"
LINKS = "http://schemas.openxmlformats.org/package/2006/relationships"
HEAD = f'xmlns:w="{MAIN}" xmlns:r="{OFFICE}" xmlns:wp="http://schemas.openxmlformats.org/drawingml/2006/wordprocessingDrawing" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"'
DOCUMENT, STYLES, LISTS, LEADS = "word/document.xml", "word/styles.xml", "word/numbering.xml", "word/_rels/document.xml.rels"


def read(program, file):
    return subprocess.run([program, file], capture_output=True, check=True).stdout


def write(program, text, file):
    with open(file + ".md", "wb") as f:
        f.write(text)
    subprocess.run([program, file + ".md", file], check=True)
    z = zipfile.ZipFile(file)
    return {n: z.read(n) for n in z.namelist()}


def shape(parts):
    return of_docx(tree.fromstring(parts[DOCUMENT]), tree.fromstring(parts[LISTS]), W)


def trip(programs, text):
    with tempfile.TemporaryDirectory() as d:
        a = write(programs[1], text, d + "/a.docx")
        m = read(programs[0], d + "/a.docx")
        b = write(programs[1], m, d + "/b.docx")
        return a, m, shape(a) == shape(b)


def only(parts):
    """The parts without what the program does not look at, so that the cases stay short."""
    used = parts[DOCUMENT].decode()
    s = tree.fromstring(parts[STYLES])
    for x in list(s):
        if x.tag != W + "style" or f'"{x.get(W + "styleId")}"' not in used:
            s.remove(x)
        else:
            for y in list(x):
                if y.tag not in (W + "name", W + "basedOn"):
                    x.remove(y)
    n = tree.fromstring(parts[LISTS])
    for x in n.iter(W + "lvl"):
        for y in list(x):
            if y.tag not in (W + "start", W + "numFmt"):
                x.remove(y)
    for x in list(n.iter(W + "abstractNum")):
        for y in list(x):
            if f'<w:ilvl w:val="{y.get(W + "ilvl")}"/>' not in used:
                x.remove(y)
    tree.register_namespace("w", MAIN)
    return [parts[DOCUMENT], tree.tostring(s), tree.tostring(n), parts[LEADS]]


TEXTS = ["a", "foo", "bar 1", "1.", "2)", "한글", "다.", "。", "é", "(", ")", ".", "!", "*", "**", "_", "__", "`", "``", "~", "~~", "<b>", "</em>", "<", "&",
         "&amp;", "&#35;", "[", "]", "[x](y)", "\\", "\\*", "#", "##", "+", "-", "---", "=", "===", ">", " ", "  ", "|", ":", "'", '"', "🎉", "\u00a0", "http://a.b/c_d_e", "a_b"]


def drawn(seed):
    """Paragraphs, each of runs: the text, its looks (1 bold, 2 slanted, 4 struck out), and whether it is a link."""
    r = random.Random(seed)
    return [[("".join(r.choice(TEXTS) for _ in range(r.choice([1, 1, 2, 4]))), r.choice([0, 0, 1, 1, 2, 2, 3, 4, 5, 7]), r.random() < 0.1)
             for _ in range(r.choice([1, 2, 3, 5]))] for _ in range(r.choice([1, 1, 2]))]


def document(ps):
    o = f"<w:document {HEAD}><w:body>"
    for runs in ps:
        o += "<w:p>"
        for t, look, link in runs:
            marks = "".join(f"<w:{n}/>" for i, n in enumerate(("b", "i", "strike")) if look >> i & 1)
            x = f'<w:r><w:rPr>{marks}</w:rPr><w:t xml:space="preserve">{escape(t)}</w:t></w:r>'
            o += f'<w:hyperlink r:id="L">{x}</w:hyperlink>' if link else x
        o += "</w:p>"
    return (o + "</w:body></w:document>").encode()


LEAD = f'<Relationships xmlns="{LINKS}"><Relationship Id="L" Type="x/hyperlink" Target="http://x.y/a_(b) c&amp;copy=1"/></Relationships>'.encode()


class Heard(HTMLParser):
    """The paragraphs of HTML, each letter with its looks."""

    def __init__(self):
        super().__init__()
        self.open, self.out, self.now, self.odd = [0, 0, 0], [], None, []

    def handle_starttag(self, t, a):
        if t == "p":
            self.now = []
            self.out.append(self.now)
        elif t in ("strong", "em", "del"):
            self.open[("strong", "em", "del").index(t)] += 1
        elif t not in ("a", "br"):
            self.odd.append(t)

    def handle_endtag(self, t):
        if t in ("strong", "em", "del"):
            self.open[("strong", "em", "del").index(t)] -= 1

    def handle_data(self, s):
        for c in s:
            if not c.isspace():
                (self.odd if self.now is None else self.now).append((c, sum(1 << i for i in range(3) if self.open[i])))


def looks(programs, seed):
    ps = drawn(seed)
    parts = [document(ps), b"", b"", LEAD]
    with tempfile.TemporaryDirectory() as d:
        with zipfile.ZipFile(d + "/a.docx", "w") as z:
            z.writestr(DOCUMENT, parts[0])
            z.writestr(LEADS, LEAD)
        r = subprocess.run([programs[0], d + "/a.docx"], capture_output=True, check=True)
    h = subprocess.run([programs[2], "-f", "gfm-tex_math_dollars-emoji-autolink_bare_uris", "-t", "html", "--wrap=none"], input=r.stdout, capture_output=True, check=True)
    p = Heard()
    p.feed(h.stdout.decode())
    want = [[(c, look) for t, look, _ in runs for c in t if not c.isspace()] for runs in ps if "".join(t for t, _, _ in runs).strip(" \n\t")]
    return parts, r.stdout, p.out == want and not p.odd, bool(r.stderr)


def para(inside, more=""):
    return f"<w:p>{'<w:pPr>' + more + '</w:pPr>' if more else ''}{inside}</w:p>"


def run(text, more=""):
    return f"<w:r>{'<w:rPr>' + more + '</w:rPr>' if more else ''}<w:t>{text}</w:t></w:r>"


def style(n, name, more=""):
    return f'<w:style w:type="paragraph" w:styleId="{n}"><w:name w:val="{name}"/>{more}</w:style>'


# What `md2docx` does not write: styles that stand on others, letters turned off, what is hidden or taken out, fields, cells over columns.
MORE = [
    [para(run("Title"), '<w:pStyle w:val="T"/>') + para(run("one"), '<w:pStyle w:val="A"/>') + para(run("two"), '<w:outlineLvl w:val="1"/>') + para(run("text"), '<w:pStyle w:val="N"/>'),
     style("T", "Title") + style("A", "mine", '<w:basedOn w:val="H"/>') + style("H", "heading 3") + style("N", "Normal")],
    [para(run("a", "<w:b/>") + run("b", '<w:b w:val="0"/>') + run("c", '<w:b w:val="false"/>') + run("d", '<w:i w:val="1"/>') + run("e", "<w:vanish/>") + run("f", "<w:dstrike/>"))],
    [para("<w:del><w:r><w:delText>gone</w:delText></w:r></w:del><w:ins>" + run("new") + "</w:ins>" + "<w:r><w:tab/><w:t>x</w:t><w:br/><w:t>y</w:t><w:noBreakHyphen/><w:cr/></w:r>")],
    [para('<w:r><w:fldChar w:fldCharType="begin"/></w:r><w:r><w:instrText>PAGE</w:instrText></w:r><w:r><w:fldChar w:fldCharType="separate"/></w:r>' + run("7") + '<w:r><w:fldChar w:fldCharType="end"/></w:r>')],
    ["<w:tbl><w:tr>" + "<w:tc>" + para(run("a")) + para(run("b|")) + "</w:tc><w:tc>" + para(run("c", "<w:b/>")) + "</w:tc></w:tr><w:tr><w:tc><w:tcPr><w:gridSpan w:val=\"2\"/></w:tcPr>" + para(run("wide")) + "</w:tc></w:tr></w:tbl>" + para(run("after"))],
    [para(run("one"), '<w:pStyle w:val="Q"/>') + para(run("two"), '<w:pStyle w:val="Q"/>') + para(run("three")), style("Q", "Quote")],
    [para("<w:r><w:drawing><wp:inline><wp:docPr id='1' name='n' descr='a [small] one'/><a:blip r:embed='P'/></wp:inline></w:drawing></w:r>" + run("!") + "<w:r><w:drawing><wp:docPr id='2' title='t'/><a:blip r:embed='none'/></w:drawing></w:r>"),
     "", '<Relationship Id="O" Target="other"/><Relationship Id="P" Type="x/image" Target="media/a b.png"/>'],
    [para("") + para("")], ["<w:sectPr/>"],
]


def main():
    programs, spec = sys.argv[1:4], [x["markdown"].encode() for x in json.load(open(sys.argv[4], encoding="utf-8"))]
    count = int(sys.argv[5]) if len(sys.argv) > 5 else 2000

    def case(parts, m, sound=True):
        print(f"|{field(chr(0).encode().join(parts))}|{field(m + (b'' if sound else b'?'))}")

    with ThreadPoolExecutor(3) as pool:
        bad = 0
        for i, (a, m, same) in enumerate(pool.map(lambda t: trip(programs, t), spec)):
            bad += not same
            if not same:
                print("trip", spec[i], m, sep="\n    ", file=sys.stderr)
            if i % 7 == 0 and len(a[DOCUMENT]) < 4000:
                case(only(a), m)
        odd = doubt = 0
        for i, (parts, m, same, doubted) in enumerate(pool.map(lambda s: looks(programs, s), range(count))):
            odd += not same
            doubt += doubted
            if not same:
                print("looks", i, m, sep="\n    ", file=sys.stderr)
            if i % (count // 100) == 0:
                case(parts, m, not doubted)
    for body, styles, leads in ((*x, "", "")[:3] for x in MORE):
        parts = [f"<w:document {HEAD}><w:body>{body}</w:body></w:document>".encode(), f"<w:styles {HEAD}>{styles}</w:styles>".encode(), b"", f'<Relationships xmlns="{LINKS}">{leads}</Relationships>'.encode()]
        with tempfile.TemporaryDirectory() as d:
            with zipfile.ZipFile(d + "/a.docx", "w") as z:
                z.writestr(DOCUMENT, parts[0])
                z.writestr(STYLES, parts[1])
                z.writestr(LEADS, parts[3])
            m = read(programs[0], d + "/a.docx")
        print("more", m, file=sys.stderr)
        case(parts, m)
    print(f"{len(spec)} examples, {bad} differ; {count} drawn, {odd} differ, {doubt} in doubt", file=sys.stderr)


if __name__ == "__main__":
    main()
