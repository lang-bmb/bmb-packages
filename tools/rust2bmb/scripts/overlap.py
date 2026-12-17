#!/usr/bin/env python3
"""How much of a hand-written package `rust2bmb --extract` names.

    overlap.py EXTRACT.json PACKAGE_DIR

EXTRACT.json is the output of `rust2bmb --extract` on the origin crate, and
PACKAGE_DIR a package of this repository (src/*.bmb, tests/cases.txt and the
other case files package.json lists). Counts, and prints as JSON:

  functions  public functions of the origin whose name is a function of the
             package's units (`fn NAME`);
  tests      tests of the origin whose name stands in a comment of a case file;
  literals   distinct string literals of the origin's assertions that are a
             whole field (ARGS word, STDIN or STDOUT) of some case, and those
             that are only part of one (a driver may print `error: ` first).

Names are compared as text. A port may rename a function or fold two tests
into one: what is not matched is listed, to be read by a person.
"""
import json
import pathlib
import re
import sys


def unescape(field):
    """A case field with the escapes \\\\ and \\xHH read."""
    return re.sub(
        r"\\(\\|x[0-9a-fA-F]{2})",
        lambda m: "\\" if m.group(1) == "\\" else chr(int(m.group(1)[1:], 16)),
        field,
    )


def main():
    if len(sys.argv) != 3:
        sys.exit(__doc__)
    found = json.loads(pathlib.Path(sys.argv[1]).read_text())
    package = pathlib.Path(sys.argv[2])
    manifest = json.loads((package / "package.json").read_text())

    source = "".join(p.read_text() for p in sorted((package / "src").glob("*.bmb")))
    defined = set(re.findall(r"\bfn\s+([A-Za-z_][A-Za-z0-9_]*)", source))

    comments, fields = [], set()
    for suite in manifest.get("tests", []):
        for name in suite.get("cases", []):
            for line in (package / "tests" / name).read_text().splitlines():
                if line.startswith("#"):
                    comments.append(line)
                elif line.strip():
                    parts = line.split("|")
                    for word in parts[0].split(" "):
                        fields.add(unescape(word))
                    for part in parts:
                        fields.add(unescape(part))
    comment_text = "\n".join(comments)

    names = [f["name"] for f in found["functions"]]
    fn_hit = [n for n in names if n in defined]
    tests = [t["name"] for t in found["tests"]]
    test_hit = [t for t in tests if re.search(r"\b" + re.escape(t) + r"\b", comment_text)]
    literals = sorted(
        {l for t in found["tests"] for a in t["assertions"] for l in a["literals"]}
    )
    lit_hit = [l for l in literals if l in fields]
    whole = "\n".join(sorted(fields))
    lit_part = [l for l in literals if l not in fields and l in whole]

    json.dump(
        {
            "functions": {
                "origin": len(names),
                "in_package": len(fn_hit),
                "missing": sorted(set(names) - set(fn_hit)),
            },
            "tests": {
                "origin": len(tests),
                "named_in_cases": len(test_hit),
                "missing": [t for t in tests if t not in test_hit],
            },
            "literals": {
                "distinct": len(literals),
                "a_field_of_a_case": len(lit_hit),
                "part_of_a_field": len(lit_part),
                "missing": [l for l in literals if l not in lit_hit and l not in lit_part],
            },
            "assertions": sum(len(t["assertions"]) for t in found["tests"]),
            "cases": sum(
                1
                for suite in manifest.get("tests", [])
                for name in suite.get("cases", [])
                for line in (package / "tests" / name).read_text().splitlines()
                if line.strip() and not line.startswith("#")
            ),
        },
        sys.stdout,
        indent=2,
        ensure_ascii=False,
    )
    print()


if __name__ == "__main__":
    main()
