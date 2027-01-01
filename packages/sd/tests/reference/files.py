#!/usr/bin/env python3
"""Checks what the program does to files: the cases of the origin's own tests, and then steps that fail.

usage: files.py SD

For the second part the system refuses each step of changing a file, one after the other, or the program is killed there.
A library put in front of the C library (built here with cc) counts the calls that touch files. The call of
a given number fails with "no space left", writes half and fails from then on, or kills the program.
Whatever happens, the old bytes or the new ones must stand whole in the file, or the old ones in the copy
beside it, and only an end with 0 may mean that the file is changed."""
import collections
import os
import subprocess
import sys
import tempfile

CODE = r"""
#define _GNU_SOURCE
#include <dlfcn.h>
#include <errno.h>
#include <signal.h>
#include <stdarg.h>
#include <stdlib.h>
#include <string.h>
#include <sys/types.h>
#include <unistd.h>
static int seen = 0;
static int hit(void) {
  const char *n = getenv("FAULT_AT"), *h = getenv("FAULT_HOW");
  if (!n || !h) return 0;
  int at = atoi(n), now = ++seen;
  if (h[0] == 'k' && now == at) kill(getpid(), SIGKILL);
  if (h[0] == 'e') return now == at;
  if (h[0] == 'a') return now >= at;
  return 0;
}
#define NEXT(t, f) ((t)dlsym(RTLD_NEXT, f))
typedef ssize_t (*W)(int, const void *, size_t);
ssize_t write(int fd, const void *b, size_t n) {
  if (fd > 2 && hit()) {
    if (n > 1) NEXT(W, "write")(fd, b, n / 2);
    errno = ENOSPC; return -1;
  }
  return NEXT(W, "write")(fd, b, n);
}
typedef int (*O)(const char *, int, ...);
int open(const char *p, int f, ...) {
  va_list v; va_start(v, f); int m = va_arg(v, int); va_end(v);
  if (strstr(p, "fault") && hit()) { errno = EIO; return -1; }
  return NEXT(O, "open")(p, f, m);
}
int open64(const char *p, int f, ...) {
  va_list v; va_start(v, f); int m = va_arg(v, int); va_end(v);
  if (strstr(p, "fault") && hit()) { errno = EIO; return -1; }
  return NEXT(O, "open64")(p, f, m);
}
typedef int (*C)(int);
int close(int fd) { if (fd > 2 && hit()) { NEXT(C, "close")(fd); errno = EIO; return -1; } return NEXT(C, "close")(fd); }
typedef int (*U)(const char *);
int unlink(const char *p) { if (hit()) { errno = EIO; return -1; } return NEXT(U, "unlink")(p); }
"""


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
    with tempfile.TemporaryDirectory(prefix="fault-") as d:
        with open(d + "/f.c", "w") as f:
            f.write(CODE)
        subprocess.run(["cc", "-shared", "-fPIC", "-o", d + "/f.so", d + "/f.c", "-ldl"], check=True)
        old, new = b"one foo two\n" * 900, b"one barbaz two\n" * 900
        name, copy = d + "/fault.txt", d + "/fault.txt.sd-old"
        runs = bad = 0
        ends = collections.Counter()
        for how in ("error", "all", "kill"):
            for at in range(1, 200):
                with open(name, "wb") as f:
                    f.write(old)
                os.chmod(name, 0o751)
                env = dict(os.environ, LD_PRELOAD=d + "/f.so", FAULT_AT=str(at), FAULT_HOW=how)
                p = subprocess.run([sd, "foo", "barbaz", name], env=env, capture_output=True)
                with open(name, "rb") as f:
                    now = f.read()
                kept = None
                if os.path.exists(copy):
                    with open(copy, "rb") as f:
                        kept = f.read()
                    os.remove(copy)
                runs += 1
                ends[(how, p.returncode, 'old' if now == old else 'new' if now == new else 'part', kept is not None)] += 1
                fine = os.stat(name).st_mode & 0o777 == 0o751
                fine = fine and (now == old or kept == old or now == new)
                if p.returncode == 0:
                    fine = fine and now == new and kept is None
                elif p.returncode == 1:
                    told = b".sd-old" in p.stderr
                    fine = fine and p.stderr != b"" and (now == old or told) and (kept is None or told)
                if not fine:
                    bad += 1
                    print(how, at, p.returncode, now == old, now == new, kept and len(kept), p.stderr)
                if p.returncode == 0 and how != "error" or p.returncode == 0 and at > 20:
                    break
        for k, n in sorted(ends.items(), key=str):
            print("%s: end %d, the file is %s, copy %s: %d" % (*k, n))
        print("%d runs, %d bad" % (runs, bad))
        sys.exit(1 if bad or wrong else 0)


main()
