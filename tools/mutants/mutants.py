#!/usr/bin/env python3
"""What the proof and the cases of a package each catch.

usage: mutants.py PACKAGE COUNT [--seed N] [--jobs N] [--unit UNIT].. [--out FILE]

Draws COUNT programs from those that one wrong edit (`bmb mutate`) makes of the
functions of the package's units, and judges each twice: by the proof of the
function that was edited, and by running the package's cases (the suites of its
`package.json` whose lines are `args|stdin|stdout`).
Prints every program that the proof lets pass, and the counts. FILE gets one
line of JSON for each program. BMB names the compiler (default: `bmb`).
"""
import argparse
import collections
import concurrent.futures
import glob
import json
import os
import random
import re
import resource
import subprocess
import tempfile

BMB = os.environ.get("BMB", "bmb")
ENV = dict(os.environ, BMB_Z3_MEMORY_MB=os.environ.get("BMB_Z3_MEMORY_MB", "256"))


def units(package, seen):
    """The unit files of the packages that `package` depends on, then its own. Not `main`."""
    seen.add(os.path.realpath(package))
    with open(f"{package}/package.json") as f:
        needs = json.load(f).get("deps", {}).get("packages", {})
    files = []
    for need in needs.values():
        path = os.path.normpath(f"{package}/{need['path']}")
        if os.path.realpath(path) not in seen:
            files += units(path, seen)
    own = sorted(glob.glob(f"{package}/src/*.bmb"))
    return files + [f for f in own if os.path.basename(f) != "main.bmb"]


def unescaped(t):
    plain = {b"n": b"\n", b"r": b"\r", b"t": b"\t", b"\\": b"\\"}

    def one(m):
        return bytes([int(m[1][1:], 16)]) if m[1][:1] == b"x" else plain[m[1]]

    return re.sub(rb"\\(x..|[nrt\\])", one, t.encode())


def suites(package):
    """For each suite the files of its units, and the arguments, the input and the output of each case."""
    with open(f"{package}/package.json") as f:
        declared = json.load(f).get("tests", [])
    found = []
    for suite in declared:
        if suite["format"] != "args|stdin|stdout":
            continue
        lines = []
        for path in suite["cases"]:
            with open(f"{package}/tests/{path}") as f:
                lines += [x.rstrip("\n").split("|", 2) for x in f if "|" in x and x[0] != "#"]
        rows = [(args.split(), unescaped(given), unescaped(wanted)) for args, given, wanted in lines]
        found.append(([f"{package}/tests/{u}.bmb" for u in suite["units"]], rows))
    return found


def limits():
    resource.setrlimit(resource.RLIMIT_AS, (2 << 30,) * 2)
    resource.setrlimit(resource.RLIMIT_CPU, (5, 5))


def edits(package, names, files):
    """Every program that one wrong edit makes."""
    found = []
    for name in names:
        with open(f"{package}/src/{name}.bmb") as f:
            functions = re.findall(r"^    fn (\w+)", f.read(), re.M)
        for function in functions:
            cmd = [BMB, "mutate", "--def", f"{name}::{function}", *files]
            r = subprocess.run(cmd, capture_output=True, text=True)
            rows = [json.loads(l) for l in r.stdout.splitlines() if l.startswith("{")]
            found += [x for x in rows if "text" in x]
    return found


def proof(edit, files):
    """Whether the edited function is proved, and the codes of what is refused."""
    cmd = ["nice", BMB, "verify", "--def", edit["def"], *files]
    r = subprocess.run(cmd, capture_output=True, text=True, env=ENV)
    rows = [json.loads(l) for l in r.stdout.splitlines() if l.startswith("{")]
    codes = {x["code"] for x in rows if x.get("severity") == "error"}
    proved = any(x.get("def") == edit["def"] and x.get("status") == "verified" for x in rows)
    return proved, sorted(codes)


def run(files, tests, out):
    """`same`, `wrong` or `died`: what the cases of all suites say of the program."""
    told = [suite(files, drivers, wanted, out) for drivers, wanted in tests]
    return next((x for x in told if x != "same"), "same")


def suite(files, drivers, wanted, out):
    """What the cases of one suite say of the program."""
    cmd = ["nice", BMB, "emit-llvm", "--all-checks", *files, *drivers, "-o", out + ".ll"]
    if subprocess.run(cmd, capture_output=True).returncode:
        return "no build"
    cmd = ["nice", "clang", "-O1", "-w", out + ".ll", "-o", out, "-lm"]
    if subprocess.run(cmd, capture_output=True).returncode:
        return "no build"
    for args, given, answer in wanted:
        try:
            r = subprocess.run(
                [out, *args], input=given, capture_output=True, preexec_fn=limits, timeout=20
            )
        except subprocess.TimeoutExpired:
            return "died"
        if r.returncode:
            return "died"
        if r.stdout != answer:
            return "wrong"
    return "same"


def judged(edit, k, files, tests, work):
    base = f"{work}/{k}"
    os.mkdir(base)
    path = f"{base}/{edit['unit']}.bmb"
    with open(path, "w") as f:
        f.write(edit["text"])
    given = [path if os.path.basename(x) == os.path.basename(path) else x for x in files]
    proved, codes = proof(edit, given)
    row = {k: v for k, v in edit.items() if k != "text"}
    return {**row, "proved": proved, "codes": codes, "run": run(given, tests, f"{base}/a")}


def main():
    p = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    p.add_argument("package")
    p.add_argument("count", type=int)
    p.add_argument("--seed", type=int, default=1)
    p.add_argument("--jobs", type=int, default=2)
    p.add_argument("--unit", action="append")
    p.add_argument("--out")
    a = p.parse_args()
    files = units(a.package, set())
    own = [os.path.basename(f)[:-4] for f in files if f.startswith(f"{a.package.rstrip('/')}/src/")]
    made = edits(a.package, a.unit or own, files)
    drawn = random.Random(a.seed).sample(made, min(a.count, len(made)))
    print(f"{len(made)} programs, {len(drawn)} drawn", flush=True)
    tests = suites(a.package)
    with tempfile.TemporaryDirectory() as work:
        with concurrent.futures.ThreadPoolExecutor(a.jobs) as pool:
            ask = lambda x: judged(x[1], x[0], files, tests, work)
            rows = list(pool.map(ask, enumerate(drawn)))
    for r in rows:
        if r["proved"]:
            print(f"{r['def']} {r['line']}: {r['before']} -> {r['after']}: {r['run']}")
    if a.out:
        with open(a.out, "w") as f:
            f.writelines(json.dumps(r) + "\n" for r in rows)
    refused = sum(not r["proved"] for r in rows)
    left = collections.Counter(r["run"] for r in rows if r["proved"])
    found = left["wrong"] + left["died"]
    print(f"the proof refuses {refused}, the cases find {found} more, {left['same']} give the same answers")
    if left["no build"]:
        print(f"{left['no build']} did not build")


if __name__ == "__main__":
    main()
