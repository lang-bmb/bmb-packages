#!/usr/bin/env python3
"""Checks what the program does to files: the cases of the origin's own tests, and then steps that fail (`tools/reference/faults.py`).

usage: files.py SD"""
import importlib.util
import os
import subprocess
import sys
import tempfile

HERE = os.path.dirname(os.path.abspath(__file__))
SPEC = importlib.util.spec_from_file_location("faults", f"{HERE}/../../../../tools/reference/faults.py")
faults = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(faults)


def plain(sd):
    """The cases of the origin's tests/cli.rs that need a file. The origin writes matches in colour; here they are plain."""
    bad = 0
    for args, old, new, out in [
        (["abc\\d+", ""], b"abc123def", b"def", b""),
        (["a\\dc", ""], b"a7c", b"", b""),
        (["-n", "1", "foo", "bar"], b"foo\nfoo\nfoo", b"bar\nfoo\nfoo", b""),
        (["-p", "abc\\d+", ""], b"abc123def", b"abc123def", b"def\n"),
        (["--preview", "-n", "1", "foo", "bar"], b"foo\nfoo\nfoo", b"foo\nfoo\nfoo", b"bar\nfoo\nfoo\n"),
        (["nothing", "x"], b"foo", b"foo", b""),
    ]:
        for how in ("file", "link", "hard"):
            with tempfile.TemporaryDirectory(prefix="files-") as d:
                real, name = d + "/real", d + "/name"
                with open(real, "wb") as f:
                    f.write(old)
                os.chmod(real, 0o640)
                if how == "file":
                    name = real
                elif how == "link":
                    os.symlink("real", name)
                else:
                    os.link(real, name)
                p = subprocess.run([sd] + args + [name], capture_output=True)
                with open(real, "rb") as f:
                    now = f.read()
                kind = os.path.islink(name) == (how == "link") and os.stat(real).st_mode & 0o777 == 0o640
                if (p.returncode, now, p.stdout, kind) != (0, new, out, True) or any(x.endswith(".sd-old") for x in os.listdir(d)):
                    bad += 1
                    print(args, how, p, now)
    with tempfile.TemporaryDirectory(prefix="files-") as d:
        for n in ("a", "a.sd-old", "b"):
            with open(d + "/" + n, "wb") as f:
                f.write(b"foo " + n.encode())
        p = subprocess.run([sd, "foo", "x", d + "/a", d + "/none", d + "/b"], capture_output=True)
        held = []
        for n in ("a", "a.sd-old", "b"):
            with open(d + "/" + n, "rb") as f:
                held.append(f.read())
        if p.returncode != 1 or held != [b"foo a", b"foo a.sd-old", b"x b"] or p.stderr.count(b"error: ") != 2:
            bad += 1
            print("a copy that stands already", p, held)
    return bad


def main():
    sd = os.path.abspath(sys.argv[1])
    wrong = plain(sd)
    print("plain cases: %d bad" % wrong)
    bad = faults.sweep(lambda name: [sd, "foo", "barbaz", name], b"one foo two\n" * 900, b"one barbaz two\n" * 900, [".sd-old"])
    sys.exit(1 if bad or wrong else 0)


main()
