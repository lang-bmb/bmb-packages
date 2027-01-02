"""Unpacks archives with the program and compares the files with what Python's zipfile reads, then archives that mean harm.

usage: files.py UNZIP [ARCHIVE..]
"""
import io, os, subprocess, sys, tempfile, zipfile


def tree(d):
    out = {}
    for at, _, files in os.walk(d):
        for f in files:
            p = os.path.join(at, f)
            out[os.path.relpath(p, d)] = open(p, "rb").read()
    return out


def run(unzip, archive, d):
    return subprocess.run([unzip, archive, d], capture_output=True).returncode


def main():
    unzip = os.path.abspath(sys.argv[1])
    same = other = files = 0
    for a in sys.argv[2:]:
        try:
            with zipfile.ZipFile(a) as z:
                want = {os.path.normpath(i.filename): z.read(i) for i in z.infolist() if not i.is_dir()}
        except Exception as e:
            print("zipfile refuses", a, e)
            continue
        with tempfile.TemporaryDirectory() as t:
            rc = run(unzip, a, t + "/d")
            if rc == 0 and tree(t + "/d") == want:
                same += 1
                files += len(want)
            else:
                other += 1
                print("other:", a, rc)
    print(same, "archives are unpacked alike, with", files, "files;", other, "are not")

    bad = 0
    for name in ["../out", "a/../../out", "/tmp/unzip-out", "..\\out", "a/..", "../d-more/out"]:
        with tempfile.TemporaryDirectory() as t:
            b = io.BytesIO()
            with zipfile.ZipFile(b, "w") as z:
                z.writestr("before", "1")
                z.writestr(zipfile.ZipInfo(name), "harm")
                z.writestr("z/after", "2")
            open(t + "/a.zip", "wb").write(b.getvalue())
            os.mkdir(t + "/d")
            rc = run(unzip, t + "/a.zip", t + "/d")
            if rc != 1 or tree(t) != {"a.zip": b.getvalue(), "d/before": b"1", "d/z/after": b"2"} or os.path.exists("/tmp/unzip-out"):
                bad += 1
                print("harm:", name, rc)
    with tempfile.TemporaryDirectory() as t:
        with zipfile.ZipFile(t + "/a.zip", "w") as z:
            z.writestr("kept", "new")
        os.mkdir(t + "/d")
        open(t + "/d/kept", "w").write("old")
        if run(unzip, t + "/a.zip", t + "/d") != 1 or open(t + "/d/kept").read() != "old":
            bad += 1
            print("harm: a file was written over")
        # a link that an archive brings is a file with the text of the link, so nothing is written through it
        with zipfile.ZipFile(t + "/b.zip", "w") as z:
            i = zipfile.ZipInfo("l")
            i.external_attr = 0o120777 << 16
            z.writestr(i, "..")
            z.writestr("l/out", "harm")
        rc = run(unzip, t + "/b.zip", t + "/e")
        if rc != 1 or os.path.exists(t + "/out") or os.path.islink(t + "/e/l"):
            bad += 1
            print("harm: a link was followed")
    print(bad, "archives did harm")
    sys.exit(1 if bad or other else 0)


main()
