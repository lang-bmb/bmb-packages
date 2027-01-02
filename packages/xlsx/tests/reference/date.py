"""What xlsx_date is to give, worked out with Python's decimal numbers and dates, for the questions on the
standard input: 0 or 4 (the book counts from 1900 or 1904), a format code or a byte 2 and the number of a format,
a byte 1, a number, and a byte 0."""
import datetime
import decimal
import re
import sys

decimal.getcontext().prec = 200
MOMENT = {*range(14, 23), *range(27, 37), 45, 47, *range(50, 59)}


def look(code):
    if code[:1] == "\x02":
        n = int(code[1:])
        return "span" if n == 46 else "moment" if n in MOMENT else None
    plain = ""
    for quoted, skipped, bracket, c in re.findall(r'("[^"]*(?:"|\Z))|([\\_*](?:.|\Z))|(\[[^\]]*(?:\]|\Z))|(.)', code, re.S):
        if c == ";":
            break
        if bracket and re.fullmatch(r"\[(h+|m+|s+)(\]|\Z)", bracket, re.I):
            return "span"
        plain += c
    return "moment" if re.search("[dmyhs]", plain, re.I) else None


def text(v, how, late):
    if not how or len(v) > 100 or not re.fullmatch(r"(?=\.?[0-9])[0-9]*\.?[0-9]*([eE][-+]?[0-9]{1,2})?", v, re.A):
        return None
    x = decimal.Decimal(v)
    if x >= 3000000:
        return None
    x = x.quantize(decimal.Decimal("1e-15"), decimal.ROUND_DOWN)
    ms = int((x * 86400000).to_integral_value(decimal.ROUND_HALF_UP))
    days, ms = divmod(ms, 86400000)
    time = "%02d:%02d:%02d" % (ms // 3600000, ms // 60000 % 60, ms // 1000 % 60)
    rest = ".%03d" % (ms % 1000) if ms % 1000 else ""
    if how == "span":
        return "%02d" % (days * 24 + ms // 3600000) + time[2:] + rest
    if days == 0:
        return time + rest
    if days == 60 and not late:
        return None
    first = datetime.date(1904, 1, 1) if late else datetime.date(1899, 12, 31 if days < 60 else 30)
    try:
        d = (first + datetime.timedelta(days)).isoformat()
    except OverflowError:
        return None
    return d + (" " + time + rest if ms else "")


if __name__ == "__main__":
    for q in sys.stdin.buffer.read().decode("latin-1").split("\0")[:-1]:
        code, v = q[1:].split("\x01", 1)
        print(text(v, look(code), q[0] == "4") or "-")
