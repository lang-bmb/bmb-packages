"""What xlsx2csv is to print, worked out with Python's own zip, XML and CSV modules.

    sheet.py FILE [SHEET]     a sheet of an .xlsx file as CSV
    sheet.py                  the XML of a sheet, a byte 0 and the XML of the shared texts on the standard input
"""
import csv
import io
import re
import sys
import xml.etree.ElementTree as ET
import zipfile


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


def strings(x):
    return [gather(e, "t")[0] for e in ET.fromstring(x).iter() if name(e) == "si"]


def cells(x, shared):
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
            if (row, col) <= last:
                raise Wrong
            last = (row, col)
            yield row, col, v


def table(x, shared):
    v = list(cells(x, shared))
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
    return table(z.read(q), strings(z.read(s)) if s in z.namelist() else [])


def main():
    try:
        if len(sys.argv) > 1:
            out = book(*sys.argv[1:])
        else:
            x, _, s = sys.stdin.buffer.read().partition(b"\0")
            try:
                shared = strings(s)
            except ET.ParseError:
                shared = []
            v = list(cells(x, shared))
            large = bool(v) and v[-1][0] * max(c for _, c, _ in v) > 1000000  # as tests/driver.bmb has it
            out = "nothing\n" if large else table(x, shared) or "nothing\n"
    except Wrong:
        out = "wrong\n"
    sys.stdout.buffer.write(out.encode())


if __name__ == "__main__":
    main()
