#!/usr/bin/env python3
"""Lets each step of `change` and of `keep` fail (`tools/reference/faults.py`).

usage: files.py DRIVER    `tests/driver.bmb`, built"""
import importlib.util
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
SPEC = importlib.util.spec_from_file_location("faults", f"{HERE}/../../../../tools/reference/faults.py")
faults = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(faults)


def main():
    driver = os.path.abspath(sys.argv[1])
    old, new = b"one foo two\n" * 900, b"one barbaz two\n" * 900
    bad = faults.sweep(lambda name: [driver, "change", name, ".old", new.decode()], old, new, [".old"])
    bad += faults.sweep(lambda name: [driver, "keep", name, ".orig"], old, old, [".orig.new"], ".orig")
    sys.exit(1 if bad else 0)


main()
