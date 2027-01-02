"""Packs directories with the program, and reads the archives with Python's zipfile.

usage: files.py ZIP [DIRECTORY..]
"""
import os, subprocess, sys, tempfile, zipfile


def tree(d):
    """What stands below d, by its name: the bytes of a file, None for a directory."""
    out = {}
    for at, dirs, files in os.walk(d):
        for n in dirs + files:
            p = os.path.join(at, n)
            if os.path.islink(p):
                continue
            q = os.path.relpath(p, d)
            if os.path.isdir(p):
                out[q + "/"] = None
            elif os.path.isfile(p):
                out[q] = open(p, "rb").read()
    return out


def main():
    zip_ = os.path.abspath(sys.argv[1])
    bad = files = size = packed = 0
    for d in sys.argv[2:]:
        with tempfile.TemporaryDirectory() as t:
            a, b = t + "/a.zip", t + "/b.zip"
            rc = [subprocess.run([zip_, x, "."], cwd=d, capture_output=True).returncode for x in (a, b)]
            want = tree(d)
            with zipfile.ZipFile(a) as z:
                got = {i.filename: None if i.is_dir() else z.read(i) for i in z.infolist()}
            same = open(a, "rb").read() == open(b, "rb").read()
            if rc != [0, 0] or got != want or not same:
                bad += 1
                print("other:", d, rc, len(got), len(want), same)
            files += len(want)
            size += sum(len(v) for v in want.values() if v)
            packed += os.path.getsize(a)
    print(len(sys.argv) - 2, "directories,", files, "entries,", size, "bytes in", packed, ";", bad, "are not read as they were")

    with tempfile.TemporaryDirectory() as t:
        open(t + "/f", "w").write("1")
        open(t + "/a.zip", "w").write("kept")
        for args, want in ((["a.zip", "f"], 2), (["b.zip", "../f"], 2), (["b.zip", "/etc/hostname"], 2), (["b.zip", "none"], 2), (["c.zip", "./f"], 0)):
            rc = subprocess.run([zip_, *args], cwd=t, capture_output=True).returncode
            if rc != want:
                bad += 1
                print("other:", args, rc)
        if open(t + "/a.zip").read() != "kept" or os.path.exists(t + "/b.zip") or zipfile.ZipFile(t + "/c.zip").namelist() != ["f"]:
            bad += 1
            print("other: a file was written over, or an archive of a refused run is left")
    sys.exit(1 if bad else 0)


main()
