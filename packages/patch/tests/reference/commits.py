#!/usr/bin/env python3
"""Applies what the commits of a repository changed, and takes it back, with this program and with `git apply`.

usage: commits.py PATCH REPOSITORY SEED COUNT

For each commit drawn, the files that it touches are put into two directories as they were before, sometimes with
lines put in or taken out first, so that the changes stand elsewhere or do not fit. Both programs get the same patch.
What the directories hold then, and whether the patch was refused, has to be the same."""
import os
import random
import subprocess
import sys
import tempfile
import time


def run(args, **more):
    return subprocess.run(args, capture_output=True, **more)


def tree(d):
    out = {}
    for base, _, names in os.walk(d):
        for n in names:
            with open(os.path.join(base, n), "rb") as f:
                out[os.path.relpath(os.path.join(base, n), d)] = f.read()
    return out


def put(d, files):
    for n, t in files.items():
        os.makedirs(os.path.dirname(os.path.join(d, n)), exist_ok=True)
        with open(os.path.join(d, n), "wb") as f:
            f.write(t)


def shaken(r, files):
    """Some lines more or less in one of the files."""
    names = [n for n, t in files.items() if t.count(b"\n") > 3]
    if names:
        n = r.choice(names)
        lines = files[n].split(b"\n")
        i = r.randrange(len(lines))
        lines[i:i + r.choice([0, 0, 1])] = [b"shaken %d" % k for k in range(r.randrange(4))]
        files[n] = b"\n".join(lines)
    return files


def main():
    program, repo = os.path.abspath(sys.argv[1]), sys.argv[2]
    r = random.Random(int(sys.argv[3]))
    git = lambda *a: run(["git", "-C", repo, *a]).stdout
    commits = git("log", "--no-merges", "--format=%H", "--min-parents=1").decode().split()
    applied = refused = bad = 0
    spent = [0, 0]
    for c in r.sample(commits, min(int(sys.argv[4]), len(commits))):
        patch = git("diff", "--no-ext-diff", "-M", "-C", "-U%d" % r.choice([0, 1, 3, 3, 3, 10]) if r.random() < 0.3 else "-U3", c + "^", c)
        if len(patch) > 3000000:
            continue
        back = r.random() < 0.4
        side = c if back else c + "^"
        names = {x for x in git("diff", "--name-only", "--no-renames", "-z", c + "^", c).decode().split("\0") if x}
        files = {}
        for line in git("ls-tree", "-r", "-z", side).decode().split("\0"):
            if line and line.split("\t", 1)[1] in names and line.split()[1] == "blob" and not line.startswith("12"):
                files[line.split("\t", 1)[1]] = git("cat-file", "blob", line.split()[2])
        if r.random() < 0.4:
            files = shaken(r, files)
        with tempfile.TemporaryDirectory(prefix="commits-") as d:
            put(d + "/a", files)
            put(d + "/b", files)
            os.makedirs(d + "/a", exist_ok=True)
            os.makedirs(d + "/b", exist_ok=True)
            args = ["-R"] if back else []
            a = time.time()
            x = run(["git", "apply", "--unidiff-zero", *args], input=patch, cwd=d + "/a", env=dict(os.environ, GIT_CEILING_DIRECTORIES=d))
            b = time.time()
            y = run([program, *args], input=patch, cwd=d + "/b")
            spent = [spent[0] + b - a, spent[1] + time.time() - b]
            same = tree(d + "/a") == tree(d + "/b") and (x.returncode == 0) == (y.returncode == 0)
            if x.returncode == 0:
                applied += 1
            else:
                refused += 1
            if not same:
                bad += 1
                print(c[:12], args, "git", x.returncode, x.stderr[:300], "patch", y.returncode, y.stderr[:300])
    print("%d applied by git, %d refused, %d different; %.2f and %.2f seconds" % (applied, refused, bad, *spent))


main()
