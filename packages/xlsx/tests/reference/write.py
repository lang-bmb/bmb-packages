"""What xlsx_write is to give for a CSV text on the standard input, worked out with Python: the XML of
the sheet, a line `back`, and the CSV of the cells that hold something; or `none`. With `name`: whether
a sheet may have the text as its name, and the XML of the book. With `long`: whether a sheet holds a
field of this many characters."""
import csv
import io
import re
import sys
import xml.etree.ElementTree as ET

NUMBER = re.compile(r"-?(0|[1-9][0-9]*)(\.[0-9]*[1-9])?\Z")
NONE = re.compile("[\x00-\x08\x0b\x0c\x0e-\x1f\ufffe\uffff]")


def column(n):
    out = ""
    while n:
        n, d = divmod(n - 1, 26)
        out = chr(65 + d) + out
    return out


def is_number(x):
    return bool(NUMBER.match(x)) and x != "-0" and sum(c.isdigit() for c in x) <= 15


def text(x, cell=True):
    if cell:
        x = re.sub("_(?=x[0-9a-fA-F]{4}_)", "_x005F_", x)
    for a, b in (("&", "&amp;"), ("<", "&lt;"), (">", "&gt;"), ('"', "&quot;"), ("'", "&apos;"), ("\r", "&#13;")):
        x = x.replace(a, b)
    return x


def run(b):
    try:
        t = list(csv.reader(io.StringIO(b.decode(), newline="")))
    except UnicodeDecodeError:
        return "none\n"
    long = any(len(x.encode("utf-16-le")) // 2 > 32767 for r in t for x in r)
    if len(t) > 1048576 or long or any(len(r) > 16384 for r in t) or any(NONE.search(x) for r in t for x in r):
        return "none\n"
    out = '<?xml version="1.0" encoding="UTF-8" standalone="yes"?>\n<worksheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"><sheetData>'
    for i, r in enumerate(t):
        out += f'<row r="{i + 1}">'
        for j, x in enumerate(r):
            if is_number(x):
                out += f'<c r="{column(j + 1)}{i + 1}"><v>{x}</v></c>'
            elif x:
                out += f'<c r="{column(j + 1)}{i + 1}" t="inlineStr"><is><t xml:space="preserve">{text(x)}</t></is></c>'
        out += "</row>"
    out += "</sheetData></worksheet>"
    ET.fromstring(out.encode())  # it is well-formed
    rows = max((i + 1 for i, r in enumerate(t) if any(r)), default=0)
    cols = max((j + 1 for r in t for j, x in enumerate(r) if x), default=0)
    o = io.StringIO()
    csv.writer(o, lineterminator="\n").writerows((r + [""] * cols)[:cols] for r in t[:rows])
    return out + "\nback\n" + o.getvalue()


def name(b):
    x = b.decode(errors="replace")
    good = re.fullmatch(r"[^][:*?/\\\x00-\x1f\ufffe\uffff]+", x) and x[0] != "'" and x[-1] != "'"
    good = good and len(x.encode("utf-16-le")) // 2 <= 31 and "\ufffd" not in x
    return ("yes" if good else "no") + '''
<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<workbook xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships"><sheets><sheet name="''' + text(x, False).replace("\n", "&#10;").replace("\t", "&#9;") + '''" sheetId="1" r:id="rId1"/></sheets></workbook>'''


def long(b):
    return "a sheet\n" if int(b) <= 32767 else "none\n"


if __name__ == "__main__":
    csv.field_size_limit(1 << 30)
    sys.stdout.reconfigure(newline="")
    sys.stdout.write({"name": name, "long": long}.get(sys.argv[1] if sys.argv[1:] else "", run)(sys.stdin.buffer.read()))
