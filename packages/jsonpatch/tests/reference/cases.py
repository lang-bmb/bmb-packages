#!/usr/bin/env python3
"""Runs the program on files and compares it with the Python modules jsonpatch 1.49 and jsonpointer 3.13.

usage: cases.py LIB PORT SEED COUNT     LIB is a directory with jsonpatch.py and jsonpointer.py
       cases.py LIB PORT --suite tests.js    the cases of json-patch-tests, which the origin carries

Each question is a document, and a patch for it, a second document or a pointer. The documents are small and have few
names, so that the places that are named are often there. Answers are compared as values."""
import importlib.util
import json
import os
import random
import subprocess
import sys
import tempfile

HERE = os.path.dirname(os.path.abspath(__file__))
SPEC = importlib.util.spec_from_file_location("compare", f"{HERE}/../../../../tools/reference/compare.py")
compare = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(compare)

NAMES = ["a", "b", "a/b", "m~n", "", "é", "0", "1"]
LEAVES = [None, True, False, 0, 1, 1.5, -2, "", "a", "é\n", "😀", [], {}]
TOKENS = ["a", "b", "a~1b", "m~0n", "", "é", "0", "1", "2", "-", "01"]


def value(r, deep):
    k = r.random()
    if deep == 0 or k < 0.3:
        return r.choice(LEAVES)
    if k < 0.6:
        return [value(r, deep - 1) for _ in range(r.randrange(4))]
    return {r.choice(NAMES): value(r, deep - 1) for _ in range(r.randrange(4))}


def pointer(r, doc):
    """Most lead to a value, or to a place beside one."""
    p = ""
    while isinstance(doc, (list, dict)) and doc and r.random() < 0.7:
        k = r.choice(list(doc) if isinstance(doc, dict) else range(len(doc)))
        p += "/" + str(k).replace("~", "~0").replace("/", "~1")
        doc = doc[k]
    return p + "/" + r.choice(TOKENS) if r.random() < 0.4 else p


def patch(r, doc):
    ops = []
    for _ in range(r.randrange(1, 4)):
        o = {"op": r.choice(["add", "add", "remove", "replace", "move", "copy", "test"]), "path": pointer(r, doc)}
        if o["op"] in ("move", "copy"):
            o["from"] = pointer(r, doc)
        elif o["op"] != "remove":
            o["value"] = value(r, 1)
        if r.random() < 0.03:
            del o[r.choice(list(o))]
        ops.append(o)
    return ops


def asked(port, args, files):
    """The end of the program and what it wrote, for files of these texts."""
    with tempfile.TemporaryDirectory(prefix="cases-") as d:
        names = []
        for i, t in enumerate(files):
            names.append("%s/%d" % (d, i))
            with open(names[-1], "w", encoding="utf-8") as f:
                f.write(t)
        p = subprocess.run([port] + args + names, capture_output=True, text=True, encoding="utf-8")
        return p.returncode, json.loads(p.stdout) if p.stdout else None


def main():
    sys.path.insert(0, os.path.abspath(sys.argv[1]))
    import jsonpatch
    import jsonpointer

    port = os.path.abspath(sys.argv[2])

    def applied(doc, ops):
        try:
            return 0, jsonpatch.JsonPatch.from_string(json.dumps(ops)).apply(json.loads(json.dumps(doc)))
        except (jsonpatch.JsonPatchException, jsonpointer.JsonPointerException):
            return 2, None

    same = lambda x, y: x[0] == y[0] and compare.equal(x[1], y[1])
    bad = fine = 0
    if sys.argv[3] == "--suite":
        with open(sys.argv[4], encoding="utf-8") as f:
            tests = [t for t in json.load(f) if "patch" in t]
        for t in tests:
            end, got = asked(port, [], [json.dumps(t["doc"]), json.dumps(t["patch"])])
            if not (end == 2 if "error" in t else end == 0 and compare.equal(got, t.get("expected", got))):
                bad += 1
                print(t, end, got)
        print("%d cases, %d bad" % (len(tests), bad))
        return
    r, count = random.Random(int(sys.argv[3])), int(sys.argv[4])
    for _ in range(count):
        doc, how = value(r, 3), r.randrange(3)
        text = json.dumps(doc, ensure_ascii=r.random() < 0.5, indent=r.choice([None, 1]))
        if how == 0:
            ops = patch(r, doc)
            want, got = applied(doc, ops), asked(port, [], [text, json.dumps(ops)])
        elif how == 1:
            p = pointer(r, doc)
            try:
                want = 0, jsonpointer.resolve_pointer(doc, p)
                if isinstance(want[1], jsonpointer.EndOfList):  # `-` stands behind the last element, where no value is
                    want = 1, None
            except jsonpointer.JsonPointerException:
                want = 1, None
            got = asked(port, ["-p", p], [text])
            ops = p
        else:
            ops = value(r, 3)
            got = asked(port, ["-d"], [text, json.dumps(ops)])
            # The two may find other patches. This one has to lead there when the origin applies it.
            want = (0, None) if compare.equal(doc, ops) else (1, got[1] if got[1] and same(applied(doc, got[1]), (0, ops)) else None)
        fine += want[1] is not None
        if not same(want, got):
            bad += 1
            print(["patch", "pointer", "diff"][how], text, json.dumps(ops), "origin", want, "port", got)
    print("%d questions, %d answered with a value, %d different" % (count, fine, bad))


main()
