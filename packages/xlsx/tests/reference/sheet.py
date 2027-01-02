"""What xlsx2csv is to print, worked out with Python's own zip, XML and CSV modules.

    sheet.py FILE [SHEET]     a sheet of an .xlsx file as CSV
    sheet.py                  the XML of a sheet, of the shared texts, of the styles and of the book on the
                              standard input, with a byte 0 between them
"""
import csv
import io
import re
import sys
import xml.etree.ElementTree as ET
import zipfile

import date


class Wrong(Exception):
    pass


def name(e):
    return re.split("[}:]", e.tag)[-1] if isinstance(e.tag, str) else ""


def attribute(e, w):
    return next((v for k, v in e.attrib.items() if re.split("[}:]", k)[-1] == w), None)


def gather(e, w):
    """The texts of the elements w in e, and whether there is one; not what rPh holds."""
    out, found = "", False
    for c in e:
        if name(c) == "rPh":
            continue
        if name(c) == w:
            out, found = out + "".join(c.itertext()), True
        else:
            t, f = gather(c, w)
            out, found = out + t, found or f
    return out, found


def decoded(t):
    """_x000D_ is the character of this number; two of them are one character when they are its halves."""
    out, i = "", 0
    number = re.compile("_x([0-9a-fA-F]{4})_")
    while i < len(t):
        m = number.match(t, i)
        c = int(m[1], 16) if m else None
        n = number.match(t, m.end()) if m else None
        if m and 0xD800 <= c < 0xDC00 and n and 0xDC00 <= int(n[1], 16) < 0xE000:
            out, i = out + chr((c - 0xD800) * 1024 + int(n[1], 16) - 0xDC00 + 0x10000), n.end()
        elif m and not 0xD800 <= c < 0xE000:
            out, i = out + chr(c), m.end()
        else:
            out, i = out + t[i], i + 1
    return out


def strings(x):
    return [decoded(gather(e, "t")[0]) for e in ET.fromstring(x).iter() if name(e) == "si"]


def looks(x):
    """How each style of the book shows a number."""
    top = ET.fromstring(x)
    own, out = {}, []
    for e in top.iter():
        if name(e) == "numFmts":
            for f in e.iter():
                n = attribute(f, "numFmtId") or ""
                if name(f) == "numFmt" and re.fullmatch("[0-9]{1,9}", n):
                    own.setdefault(int(n), date.look(attribute(f, "formatCode") or ""))
    for e in top.iter():
        if name(e) == "cellXfs":
            for f in e.iter():
                if name(f) == "xf":
                    n = attribute(f, "numFmtId") or ""
                    n = int(n) if re.fullmatch("[0-9]{1,9}", n) else 0
                    out.append(own[n] if n in own else date.look("\x02%d" % n))
    return out


def is_late(x):
    e = next((e for e in ET.fromstring(x).iter() if name(e) == "workbookPr"), None)
    return e is not None and attribute(e, "date1904") in ("1", "true")


def cells(x, shared, styles=(), late=False):
    row = col = 0
    last = (0, 0)
    for e in ET.fromstring(x).iter():
        if name(e) == "row":
            r = attribute(e, "r")
            row, col = row + 1 if r is None else int(r), 0
            if not 1 <= row <= 1048576:
                raise Wrong
        elif name(e) == "c":
            r = attribute(e, "r")
            if r is None:
                row, col = max(row, 1), col + 1
            else:
                m = re.fullmatch("([A-Z]+)([0-9]+)", r)
                if not m:
                    raise Wrong
                row, col = int(m[2]), 0
                for c in m[1]:
                    col = col * 26 + ord(c) - 64
            if not (1 <= row <= 1048576 and 1 <= col <= 16384):
                raise Wrong
            t = attribute(e, "t")
            v, found = gather(e, "t" if t == "inlineStr" else "v")
            if not found:
                continue
            if t == "s":
                if not re.fullmatch("[0-9]+", v) or int(v) >= len(shared):
                    raise Wrong
                v = shared[int(v)]
            elif t == "b":
                v = "TRUE" if v == "1" else "FALSE"
            elif t not in (None, "n"):
                v = decoded(v)
            elif re.fullmatch("[0-9]{1,9}", attribute(e, "s") or ""):
                i = int(attribute(e, "s"))
                v = date.text(v, styles[i] if i < len(styles) else None, late) or v
            if (row, col) <= last:
                raise Wrong
            last = (row, col)
            yield row, col, v


def table(*a):
    v = list(cells(*a))
    if not v:
        return ""
    rows, cols = v[-1][0], max(c for _, c, _ in v)
    at = {(r, c): t for r, c, t in v}
    out = io.StringIO()
    w = csv.writer(out, lineterminator="\n")
    for r in range(1, rows + 1):
        w.writerow([at.get((r, c), "") for c in range(1, cols + 1)])
    return out.getvalue()


def book(file, which=""):
    z = zipfile.ZipFile(file)

    def path(base, to):
        return to[1:] if to.startswith("/") else base.rpartition("/")[0] + ("/" if "/" in base else "") + to

    def relations(p):
        d, s, n = p.rpartition("/")
        return [e for e in ET.fromstring(z.read(d + s + "_rels/" + n + ".rels")).iter() if name(e) == "Relationship"]

    def typed(p, w):
        return next((path(p, e.get("Target")) for e in relations(p) if e.get("Type").endswith("/" + w)), None)

    p = typed("", "officeDocument")
    sheets = [e for e in ET.fromstring(z.read(p)).iter() if name(e) == "sheet"]
    names = [e.get("name") for e in sheets]
    e = sheets[names.index(which) if which in names else int(which or 1) - 1]
    q = next(path(p, r.get("Target")) for r in relations(p) if r.get("Id") == attribute(e, "id"))
    s = typed(p, "sharedStrings")
    k = typed(p, "styles")
    return table(
        z.read(q),
        strings(z.read(s)) if s in z.namelist() else [],
        looks(z.read(k)) if k in z.namelist() else [],
        is_late(z.read(p)),
    )


def main():
    try:
        if len(sys.argv) > 1:
            out = book(*sys.argv[1:])
        else:
            x, s, k, b = (sys.stdin.buffer.read().split(b"\0") + [b""] * 3)[:4]

            def given(f, x, else_):
                try:
                    return f(x)
                except ET.ParseError:
                    return else_

            a = x, given(strings, s, []), given(looks, k, []), given(is_late, b, False)
            v = list(cells(*a))
            large = bool(v) and v[-1][0] * max(c for _, c, _ in v) > 1000000  # as tests/driver.bmb has it
            out = "nothing\n" if large else table(*a) or "nothing\n"
    except Wrong:
        out = "wrong\n"
    sys.stdout.buffer.write(out.encode())


if __name__ == "__main__":
    main()
