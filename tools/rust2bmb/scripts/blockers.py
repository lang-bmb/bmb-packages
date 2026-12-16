#!/usr/bin/env python3
"""What keeps the functions rust2bmb writes from passing `bmb check`.

    blockers.py [--bmb BMB] [--json FILE] UNIT.bmb..

The files are the units rust2bmb wrote for one crate. Two things are counted.

1. As written. `bmb check` over the units together; each diagnostic goes to
   the innermost written item whose lines hold it (a function, or else the
   type, trait, impl or constant around it). A parse error hides what comes
   after it in its file, so this table shows the first layer only.

2. Peeled. Every item a diagnostic names is taken out and the rest is
   checked again, until the rest checks: a function goes with the codes of
   the round it left in. While a file has parse errors only the item of its
   first one leaves (the others are the parser being lost), and nothing
   leaves the other files in that round (their diagnostics may be about what
   the broken file no longer declares). A function left at the end passes:
   the count is the function rows of `bmb hash` over what is left. An item
   whose every diagnostic names an item that left before it is counted as
   blocked by what it uses (`uses`), apart from the ones blocked by their
   own text.

The items are found by indentation: rust2bmb prints through prettyplease, a
unit is one `mod` whose items start at four spaces, and the functions of an
impl or a trait at eight. Standard library only.
"""
import argparse
import collections
import json
import os
import re
import subprocess
import sys
import tempfile

HEAD = re.compile(r"^(?:unsafe\s+|const\s+(?=fn)|extern\s+\"[^\"]*\"\s+)*(fn|struct|enum|trait|impl|const|type|static|use|mod|union)\b\s*(.*)$")
NAME = re.compile(r"[A-Za-z_][A-Za-z0-9_]*")
PARSE = ("E01",)  # lexer and parser codes


class Item:
    def __init__(self, kind, name, first, last, parent=None):
        self.kind, self.name, self.first, self.last, self.parent = kind, name, first, last, parent
        self.children = []

    def holds(self, line):
        return self.first <= line <= self.last


def chunks(lines, lo, hi, indent):
    """The items of lines[lo:hi] that start at `indent`: (first, last) line
    indexes. Attribute lines belong to the item after them; a line that
    starts with a closer, `where` or `{` goes on with the item before it."""
    pad = " " * indent
    out, start, headed = [], None, False
    for k in range(lo, hi):
        line = lines[k]
        if not line.strip():
            continue
        at = line.startswith(pad) and not line.startswith(pad + " ")
        body = line.strip()
        if at and not body.startswith(("}", "]", ")", "where", "{")):
            if start is None:
                start, headed = k, not body.startswith("#")
            elif headed:
                out.append((start, k - 1))
                start, headed = k, not body.startswith("#")
            elif not body.startswith("#"):
                headed = True
    if start is not None:
        end = hi - 1
        while end > start and not lines[end].startswith(pad):
            end -= 1  # the closer of what holds the items, blank lines
        out.append((start, end))
    return out


def head_of(lines, first, last, indent):
    pad = " " * indent
    for k in range(first, last + 1):
        line = lines[k]
        body = line.strip()
        if line.startswith(pad) and not line.startswith(pad + " ") and not body.startswith(("#", ")", "]", "}")):
            m = HEAD.match(body)
            if m:
                return k, m.group(1), m.group(2)
            return k, "other", body
    return first, "other", ""


def impl_type(rest):
    """`impl<..> Trait for Type<..> {` or `impl Type {`: the type's name."""
    text = rest
    if text.startswith("<"):
        depth = 0
        for i, c in enumerate(text):
            depth += c == "<"
            depth -= c == ">"
            if depth == 0:
                text = text[i + 1:]
                break
    if " for " in text:
        text = text.split(" for ", 1)[1]
    names = NAME.findall(text.split("{")[0].split("<")[0])
    return names[-1] if names else "?"


def items_of(path):
    """The items of one written unit, functions of impls and traits inside
    their parents. Line numbers are 1-based as the compiler's."""
    with open(path, encoding="utf-8") as f:
        lines = f.read().split("\n")
    unit = "?"
    for line in lines:
        if line.startswith("mod "):
            unit = NAME.findall(line[4:])[0]
            break
    out = []
    for first, last in chunks(lines, 0, len(lines), 4):
        k, kind, rest = head_of(lines, first, last, 4)
        names = NAME.findall(rest)
        name = impl_type(rest) if kind == "impl" else (names[0] if names else "?")
        top = Item(kind, f"{unit}::{name}", first + 1, last + 1)
        out.append(top)
        if kind in ("impl", "trait"):
            for a, b in chunks(lines, k + 1, last, 8):
                _, ckind, crest = head_of(lines, a, b, 8)
                cn = NAME.findall(crest)
                child = Item(ckind, f"{unit}::{name}::{cn[0] if cn else '?'}", a + 1, b + 1, top)
                top.children.append(child)
    return lines, out


def innermost(items, line):
    for it in items:
        if it.holds(line):
            for c in it.children:
                if c.holds(line):
                    return c
            return it
    return None


def check(bmb, files):
    r = subprocess.run([bmb, "check", *files], capture_output=True, text=True)
    rows = []
    for line in r.stdout.splitlines():
        try:
            row = json.loads(line)
        except ValueError:
            continue
        if "code" in row and row.get("severity") == "error":
            rows.append(row)
    return rows


def fn_ids(bmb, files, names):
    """The rows of `bmb hash` whose definition is one of the functions."""
    r = subprocess.run([bmb, "hash", *files], capture_output=True, text=True)
    got = set()
    for line in r.stdout.splitlines():
        try:
            row = json.loads(line)
        except ValueError:
            continue
        if "id" in row and row.get("def") in names:
            got.add(row["def"])
    return got


def write_without(lines, gone, path):
    """The unit with the lines of the items in `gone` blanked (line numbers
    stay, so every round's diagnostics name the lines of the first text)."""
    out = list(lines)
    for it in gone:
        for k in range(it.first - 1, it.last):
            out[k] = ""
    with open(path, "w", encoding="utf-8") as f:
        f.write("\n".join(out))


def measure(bmb, files):
    units = {}
    for path in files:
        lines, items = items_of(path)
        units[os.path.basename(path)] = (path, lines, items)

    def functions():
        for _, (_, _, items) in sorted(units.items()):
            for it in items:
                if it.kind == "fn":
                    yield it
                for c in it.children:
                    if c.kind == "fn":
                        yield c

    all_fns = list(functions())

    # 1. As written.
    written = collections.defaultdict(list)
    outside = collections.Counter()
    for row in check(bmb, files):
        _, _, items = units[os.path.basename(row["file"])]
        it = innermost(items, row["line"])
        if it is not None and it.kind == "fn":
            written[it.name].append(row["code"])
        else:
            outside[row["code"]] += 1

    # 2. Peeled.
    left_in = {}  # item name -> (round, codes, cause)
    gone = collections.defaultdict(list)  # file -> items
    gone_names = set()
    rounds = 0
    with tempfile.TemporaryDirectory() as tmp:
        paths = {name: os.path.join(tmp, name) for name in units}
        while True:
            for name, (_, lines, _) in units.items():
                write_without(lines, gone[name], paths[name])
            rows = check(bmb, sorted(paths.values()))
            if not rows:
                break
            rounds += 1
            if rounds > len(units) + sum(len(u[2]) + sum(len(i.children) for i in u[2]) for u in units.values()):
                raise SystemExit(f"blockers: no end after {rounds} rounds: {rows[0]}")
            by_file = collections.defaultdict(list)
            for row in rows:
                by_file[os.path.basename(row["file"])].append(row)
            broken = {n: [r for r in rs if r["code"].startswith(PARSE)] for n, rs in by_file.items()}
            broken = {n: rs for n, rs in broken.items() if rs}
            leaving = collections.defaultdict(list)  # (file, item) -> rows
            for name, rs in by_file.items():
                if broken:
                    if name not in broken:
                        continue
                    rs = [min(broken[name], key=lambda r: (r["line"], r["col"]))]
                for row in rs:
                    it = innermost(units[name][2], row["line"])
                    if it is None:
                        raise SystemExit(f"blockers: {name}:{row['line']}: a diagnostic outside every item: {row['message']}")
                    leaving[(name, it)].append(row)
            if not leaving:
                raise SystemExit("blockers: diagnostics remain and no item holds them")
            for (name, it), rs in leaving.items():
                uses = all(any(f"`{g}`" in r["message"] for g in gone_names) for r in rs)
                parse = any(r["code"].startswith(PARSE) for r in rs)
                cause = "parse" if parse else ("uses" if uses else "own")
                members = [it] + it.children
                for m in members:
                    if m.name not in left_in:
                        left_in[m.name] = (rounds, sorted(r["code"] for r in rs) if m is it else [], cause if m is it else "parent")
                gone[name].append(it)
            for (name, it), _ in leaving.items():
                for m in [it] + it.children:
                    gone_names.add(m.name.split("::")[-1])
        fn_names = {f.name for f in all_fns if f.name not in left_in and (f.parent is None or f.parent.name not in left_in)}
        passing = fn_ids(bmb, sorted(paths.values()), fn_names)
    return {
        "functions": len(all_fns),
        "written": {f.name: written.get(f.name, []) for f in all_fns},
        "written_outside_functions": dict(outside),
        "rounds": rounds,
        "left": {f.name: left_in[f.name] if f.name in left_in else (left_in[f.parent.name][0], [], "parent") for f in all_fns
                 if f.name in left_in or (f.parent is not None and f.parent.name in left_in)},
        "passing": sorted(passing),
        "kept_without_id": sorted(fn_names - passing),
    }


def report(m, out=sys.stdout):
    w = m["written"]
    p = lambda *a: print(*a, file=out)
    p(f"functions written: {m['functions']}")
    p("")
    p("as written (the units checked together, first layer)")
    none = sum(1 for cs in w.values() if not cs)
    one = sum(1 for cs in w.values() if len(cs) == 1)
    p(f"  functions with no diagnostic: {none}; with exactly one: {one}; with more: {m['functions'] - none - one}")
    fns, diags = collections.Counter(), collections.Counter()
    for cs in w.values():
        for c in set(cs):
            fns[c] += 1
        for c in cs:
            diags[c] += 1
    for c, n in sorted(fns.items(), key=lambda x: (-x[1], x[0])):
        p(f"  {c}: {n} functions, {diags[c]} diagnostics")
    if m["written_outside_functions"]:
        rest = ", ".join(f"{c} {n}" for c, n in sorted(m["written_outside_functions"].items()))
        p(f"  outside functions (types, traits, impl heads, constants): {rest}")
    p("")
    p(f"peeled ({m['rounds']} rounds)")
    cause = collections.Counter(v[2] for v in m["left"].values())
    p(f"  functions that pass (`bmb hash` rows): {len(m['passing'])}")
    if m["kept_without_id"]:
        p(f"  kept but without a row: {len(m['kept_without_id'])}")
    p(f"  left for their own text: {cause['own']}; at a parse error: {cause['parse']}; "
      f"for what they use: {cause['uses']}; with their impl or trait: {cause['parent']}")
    for kind in ("parse", "own", "uses"):
        fns = collections.Counter()
        for rnd, codes, c in m["left"].values():
            if c == kind:
                for code in set(codes):
                    fns[code] += 1
        if fns:
            p(f"  {kind}: " + ", ".join(f"{c} {n}" for c, n in sorted(fns.items(), key=lambda x: (-x[1], x[0]))))
    for name in m["passing"]:
        p(f"  pass {name}")


def main():
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--bmb", default=os.environ.get("BMB", "bmb"))
    ap.add_argument("--json", help="write the whole measurement to FILE")
    ap.add_argument("files", nargs="+")
    a = ap.parse_args()
    m = measure(a.bmb, a.files)
    if a.json:
        with open(a.json, "w", encoding="utf-8") as f:
            json.dump(m, f, indent=1, sort_keys=True)
            f.write("\n")
    report(m)


if __name__ == "__main__":
    main()
