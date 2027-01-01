#!/usr/bin/env python3
"""Patches written by hand, with what has to come of them and, where the two agree, what `git apply` makes of them; and then
a patch of five files where each step fails in turn (`tools/reference/faults.py` has the library that lets it).

usage: files.py PATCH
       files.py --store DRIVER > ../cases.txt    the cases by hand for `tests/driver.bmb`; each answer is looked at here"""
import importlib.util
import os
import subprocess
import sys
import tempfile

HERE = os.path.dirname(os.path.abspath(__file__))
SPEC = importlib.util.spec_from_file_location("faults", f"{HERE}/../../../../tools/reference/faults.py")
faults = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(faults)

A = b"1\n2\n3\n"
H = b"@@ -1,3 +1,3 @@\n 1\n-2\n+two\n 3\n"
B = b"1\ntwo\n3\n"
NEW = b"@@ -0,0 +1 @@\n+x\n"
GONE = b"@@ -1,3 +0,0 @@\n-1\n-2\n-3\n"


def names(a, b):
    return b"--- " + a + b"\n+++ " + b + b"\n"


def git(a, b, *more):
    return b"diff --git " + a + b" " + b + b"\n" + b"".join(x + b"\n" for x in more)


# What it is, the files before, the patch, the arguments, the end, the files that are others then (None: gone), whether git does the same.
CASES = [
    ("a change", {"f": A}, names(b"a/f", b"b/f") + H, [], 0, {"f": B}, 1),
    ("words before and behind it", {"f": A}, b"From: x\nSubject: y\n---\n f | 2 +-\n\n" + git(b"a/f", b"b/f", b"index 1..2 100644") + names(b"a/f", b"b/f") + H + b"-- \n2.40\n", [], 0, {"f": B}, 1),
    ("the times of diff -u", {"f": A}, names(b"f.orig\t2020-01-01 00:00:00", b"f\t2020-01-02 00:00:00") + H, ["-p", "0"], 0, {"f": B}, 1),
    ("-p 3", {"f": A}, names(b"/x/y/f", b"/z/w/f") + H, ["-p", "3"], 0, {"f": B}, 1),
    ("too few parts for -p", {"f": A}, names(b"a/f", b"b/f") + H, ["-p", "2"], 2, {}, 1),
    ("a file in a directory", {"d/e/f": A}, names(b"a/d/e/f", b"b/d/e/f") + H, [], 0, {"d/e/f": B}, 1),
    ("a new file in new directories", {}, names(b"/dev/null", b"b/p/q/n") + NEW, [], 0, {"p/q/n": b"x\n"}, 1),
    ("a new file that is there", {"n": A}, names(b"/dev/null", b"b/n") + NEW, [], 1, {}, 1),
    ("a file removed", {"f": A, "g": A}, names(b"a/f", b"/dev/null") + GONE, [], 0, {"f": None}, 1),
    ("a file removed that holds more", {"f": A + b"4\n"}, names(b"a/f", b"/dev/null") + GONE, [], 1, {}, 1),
    ("an empty file made", {}, git(b"a/n", b"b/n", b"new file mode 100644", b"index 0000000..e69de29"), [], 0, {"n": b""}, 1),
    ("an empty file removed", {"n": b"", "m": b""}, git(b"a/n", b"b/n", b"deleted file mode 100644", b"index e69de29..0000000"), [], 0, {"n": None}, 1),
    ("a move", {"f": A}, git(b"a/f", b"b/d/g", b"similarity index 100%", b"rename from f", b"rename to d/g"), [], 0, {"f": None, "d/g": A}, 1),
    ("a move with a change", {"f": A}, git(b"a/f", b"b/g", b"similarity index 70%", b"rename from f", b"rename to g") + names(b"a/f", b"b/g") + H, [], 0, {"f": None, "g": B}, 1),
    ("a move taken back", {"g": B}, git(b"a/f", b"b/g", b"similarity index 70%", b"rename from f", b"rename to g") + names(b"a/f", b"b/g") + H, ["-R"], 0, {"g": None, "f": A}, 1),
    ("a move onto a file", {"f": A, "g": A}, git(b"a/f", b"b/g", b"similarity index 100%", b"rename from f", b"rename to g"), [], 1, {}, 1),
    ("a copy with a change", {"f": A}, git(b"a/f", b"b/g", b"similarity index 70%", b"copy from f", b"copy to g") + names(b"a/f", b"b/g") + H, [], 0, {"g": B}, 1),
    ("a copy of what the patch changes", {"f": A}, git(b"a/f", b"b/f") + names(b"a/f", b"b/f") + H + git(b"a/f", b"b/g", b"similarity index 100%", b"copy from f", b"copy to g"), [], 0, {"f": B, "g": A}, 1),
    ("a move, and a new file of the old name", {"f": A}, git(b"a/f", b"b/g", b"similarity index 100%", b"rename from f", b"rename to g") + git(b"a/f", b"b/f", b"new file mode 100644") + names(b"/dev/null", b"b/f") + NEW, [], 0, {"g": A, "f": b"x\n"}, 1),
    ("a mode", {"f": A}, git(b"a/f", b"b/f", b"old mode 100644", b"new mode 100755"), [], 0, {}, 1),
    ("a name in quotes", {"é \"q\"": A}, git(b'"a/\\303\\251 \\"q\\""', b'"b/\\303\\251 \\"q\\""') + names(b'"a/\\303\\251 \\"q\\""', b'"b/\\303\\251 \\"q\\""') + H, [], 0, {"é \"q\"": B}, 1),
    ("a name with a blank", {"a b": A}, git(b"a/a b", b"b/a b") + names(b"a/a b\t", b"b/a b\t") + H, [], 0, {"a b": B}, 1),
    ("two patches for one file", {"f": A}, names(b"a/f", b"b/f") + H + names(b"a/f", b"b/f") + H.replace(b"-2\n+two", b"-two\n+2!"), [], 0, {"f": b"1\n2!\n3\n"}, 1),
    ("the second file does not fit", {"f": A, "g": B}, names(b"a/f", b"b/f") + H + names(b"a/g", b"b/g") + H, [], 1, {}, 1),
    ("the second file is not there", {"f": A}, names(b"a/f", b"b/f") + H + names(b"a/g", b"b/g") + H, [], 1, {}, 1),
    ("--check", {"f": A}, names(b"a/f", b"b/f") + H, ["--check"], 0, {}, 1),
    ("--check that does not fit", {"f": B}, names(b"a/f", b"b/f") + H, ["--check"], 1, {}, 1),
    ("no newline at the end", {"f": b"1"}, names(b"a/f", b"b/f") + b"@@ -1 +1,2 @@\n-1\n\\ No newline at end of file\n+1\n+2\n\\ No newline at end of file\n", [], 0, {"f": b"1\n2"}, 1),
    ("and taken back", {"f": b"1\n2"}, names(b"a/f", b"b/f") + b"@@ -1 +1,2 @@\n-1\n\\ No newline at end of file\n+1\n+2\n\\ No newline at end of file\n", ["-R"], 0, {"f": b"1"}, 1),
    ("lines that look like heads", {"f": b"-- a\n++ b\n"}, names(b"a/f", b"b/f") + b"@@ -1,2 +1,2 @@\n--- a\n-++ b\n+++ c\n+-- d\n", [], 0, {"f": b"++ c\n-- d\n"}, 1),
    ("lines that end with a return", {"f": b"1\r\n2\r\n"}, names(b"a/f", b"b/f") + b"@@ -1,2 +1,2 @@\n 1\r\n-2\r\n+3\r\n", [], 0, {"f": b"1\r\n3\r\n"}, 1),
    ("bytes that are no UTF-8", {"f": b"\xff\n"}, names(b"a/f", b"b/f") + b"@@ -1 +1 @@\n-\xff\n+\xfe\n", [], 0, {"f": b"\xfe\n"}, 1),
    ("a hunk cut short", {"f": A}, names(b"a/f", b"b/f") + b"@@ -1,3 +1,3 @@\n 1\n-2\n", [], 2, {}, 1),
    ("no patch", {"f": A}, b"hello\n", [], 2, {}, 1),
    ("a line that is nearly a head", {"f": A}, b"*-- a/f\n+++ b/f\n" + H, [], 2, {}, 1),
    ("-p 0 with one name", {"f": A}, names(b"f", b"f") + H, ["-p", "0"], 0, {"f": B}, 1),
    ("-p 0 and a file removed", {"f": A, "g": A}, names(b"f", b"/dev/null") + GONE, ["-p", "0"], 0, {"f": None}, 1),
    ("the ninth line", {"f": b"a\n" * 8 + A}, names(b"a/f", b"b/f") + H.replace(b"-1,3 +1,3", b"-9,3 +9,3"), [], 0, {"f": b"a\n" * 8 + B}, 1),
    ("a name with letters that do not show", {"a\tb\ac\bd\ve": A}, git(b'"a/a\\tb\\ac\\bd\\ve"', b'"b/a\\tb\\ac\\bd\\ve"') + names(b'"a/a\\tb\\ac\\bd\\ve"', b'"b/a\\tb\\ac\\bd\\ve"') + H, [], 0, {"a\tb\ac\bd\ve": B}, 1),
    ("a hunk of no file", {"f": A}, H, [], 2, {}, 1),
    ("a file that is no text", {"f": A}, git(b"a/f", b"b/f", b"index 1..2 100644", b"Binary files a/f and b/f differ"), [], 2, {}, 1),
    ("a name that leads out", {"f": A}, names(b"/dev/null", b"b/../n") + NEW, [], 1, {}, 1),
    ("a name from the root", {"f": A}, names(b"/dev/null", b"/tmp/n") + NEW, ["-p", "0"], 1, {}, 0),
    ("a name of git's", {"f": A}, names(b"/dev/null", b"b/.git/hooks/n") + NEW, [], 1, {}, 1),
    ("the same in other letters", {"f": A}, names(b"/dev/null", b"b/d/.GIT/n") + NEW, [], 1, {}, 1),
]


def tree(d):
    out = {}
    for base, _, found in os.walk(d):
        for n in found:
            with open(os.path.join(base, n), "rb") as f:
                out[os.path.relpath(os.path.join(base, n), d)] = f.read()
    return out


def put(d, files):
    os.makedirs(d)
    for n, t in files.items():
        os.makedirs(os.path.dirname(os.path.join(d, n)), exist_ok=True)
        with open(os.path.join(d, n), "wb") as f:
            f.write(t)


def plain(program):
    bad = 0
    for what, files, patch, args, end, others, alike in CASES:
        want = {n: t for n, t in {**files, **others}.items() if t is not None}
        with tempfile.TemporaryDirectory(prefix="files-") as d:
            put(d + "/a", files)
            put(d + "/b", files)
            p = subprocess.run([program] + args, input=patch, cwd=d + "/a", capture_output=True)
            strip = ["-p%s" % args[1]] if args[:1] == ["-p"] else args
            g = subprocess.run(["git", "apply"] + strip, input=patch, cwd=d + "/b", capture_output=True, env=dict(os.environ, GIT_CEILING_DIRECTORIES=d))
            if p.returncode != end or tree(d + "/a") != want or (end > 0) != (p.stderr != b""):
                bad += 1
                print(what, p, tree(d + "/a"))
            if alike and ((g.returncode == 0) != (end == 0) or tree(d + "/b") != want):
                bad += 1
                print(what, "git does otherwise", g, tree(d + "/b"))
    with tempfile.TemporaryDirectory(prefix="files-") as d:
        put(d + "/a", {"f": A})
        put(d + "/out", {"f": A})
        os.symlink("../out", d + "/a/l")
        os.symlink("f", d + "/a/s")
        for name in (b"l/f", b"s", b"l/n"):
            p = subprocess.run([program, "-d", d + "/a"], input=names(b"a/" + name, b"b/" + name) + H if name != b"l/n" else names(b"/dev/null", b"b/l/n") + NEW, capture_output=True)
            if p.returncode != 1 or tree(d + "/out") != {"f": A} or not os.path.islink(d + "/a/s"):
                bad += 1
                print("through a link", name, p)
    return bad


def steps(program):
    """Each step of a patch that changes, makes, moves and removes files fails, once or from there on."""
    files = {"a": A * 900, "gone": A, "old": A, "z/y": A}
    patch = names(b"a/a", b"b/a") + H + names(b"a/gone", b"/dev/null") + GONE + git(b"a/old", b"b/m/new", b"similarity index 70%", b"rename from old", b"rename to m/new") + names(b"a/old", b"b/m/new") + H + names(b"/dev/null", b"b/n/o") + NEW + names(b"a/z/y", b"b/z/y") + H
    after = {"a": B + A * 899, "m/new": B, "n/o": b"x\n", "z/y": B}
    runs = bad = 0
    ends = {}
    with tempfile.TemporaryDirectory(prefix="fault-") as d:
        with open(d + "/f.c", "w") as f:
            f.write(faults.CODE)
        subprocess.run(["cc", "-shared", "-fPIC", "-o", d + "/f.so", d + "/f.c", "-ldl"], check=True)
        with open(d + "/p", "wb") as f:
            f.write(patch)
        for how in ("error", "all", "kill"):
            well = 0
            for at in range(1, 600):
                w = "%s/%s%d" % (d, how, at)
                put(w, files)
                p = subprocess.run([program, "-d", w, d + "/p"], env=dict(os.environ, LD_PRELOAD=d + "/f.so", FAULT_AT=str(at), FAULT_HOW=how), capture_output=True)
                now = tree(w)
                runs += 1
                kind = "new" if now == after else "old" if now == files else "between"
                ends[(how, p.returncode, kind)] = ends.get((how, p.returncode, kind), 0) + 1
                # Nothing is lost: what was there stands somewhere whole, or what was to come of it does.
                whole = all(t in now.values() for n, t in files.items() if n != "old" and now.get(n) != after.get(n)) and (A in now.values() or now.get("m/new") == B)
                # What it says is so: that all is as it was, or that all is done but for copies that it names.
                said = p.stderr.decode()
                extra = [n for n in now if n not in after and n not in files]
                if p.returncode == 0:
                    fine = kind == "new"
                elif p.returncode < 0:
                    fine = True
                elif "every file is as it was" in said:
                    fine = kind == "old"
                elif "the patch is applied" in said:
                    fine = {n: t for n, t in now.items() if n not in extra} == after and all(n in said for n in extra)
                else:
                    fine = said != "" and (kind == "old" or how == "all" and all(n in said for n in extra))
                fine = fine and whole
                if not fine:
                    bad += 1
                    print(how, at, p.returncode, kind, {n: len(t) for n, t in now.items()}, p.stderr)
                well = well + 1 if p.returncode == 0 else 0
                if well == (10 if how == "error" else 1):
                    break
    for k, n in sorted(ends.items()):
        print("%s: end %d, all is %s: %d" % (*k, n))
    print("%d runs, %d bad" % (runs, bad))
    return bad


def store(driver):
    """What the driver answers, when it is what the case says."""
    escaped = lambda b: "".join("\\\\" if c == 92 else "\\n" if c == 10 else chr(c) if 32 <= c < 127 and c not in b"|#" else "\\x%02x" % c for c in b)
    print("# Written by tests/reference/files.py --store: the patches by hand, which `git apply` answers the same | the files then")
    for what, files, patch, args, end, others, _ in CASES:
        if "--check" in args:
            continue
        o = b"-1" if "-R" in args else args[1].encode() if args else b"1"
        q = b"".join(x + b"\x1f" for x in [o] + [y for n, t in files.items() for y in (n.encode(), t)]) + b"\x1e" + patch
        a = subprocess.run([driver], input=q, capture_output=True).stdout
        for n, t in others.items():
            if a[:1] != b"!" and (n.encode() + (b" gone\n" if t is None else b" [" + t + b"]\n")) not in a:
                sys.exit("%s: %s" % (what, a))
        if (a[:1] == b"!") != (end > 0):
            sys.exit("%s: %s" % (what, a))
        print("|%s|%s" % (escaped(q), escaped(a)))


def main():
    if sys.argv[1] == "--store":
        return store(sys.argv[2])
    program = os.path.abspath(sys.argv[1])
    wrong = plain(program)
    print("%d cases, %d bad" % (len(CASES) + 3, wrong))
    wrong += steps(program)
    sys.exit(1 if wrong else 0)


main()
