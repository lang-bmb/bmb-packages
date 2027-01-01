"""Runs a program that changes a file, and lets each step fail.

A library put in front of the C library (built here with cc) counts the calls that touch files. The call of
a given number fails with "no space left", or writes half and fails from then on, or kills the program.
Whatever happens, the old bytes or the new ones must stand whole in the file, or the old ones in a copy
beside it, and only an end with 0 may mean that the file is changed."""
import collections
import os
import subprocess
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
typedef int (*A)(int, const char *, int);
int unlinkat(int at, const char *p, int f) { if (hit()) { errno = EIO; return -1; } return NEXT(A, "unlinkat")(at, p, f); }
typedef ssize_t (*D)(int, void *, size_t);
ssize_t read(int fd, void *b, size_t n) { if (fd > 2 && hit()) { errno = EIO; return -1; } return NEXT(D, "read")(fd, b, n); }
typedef int (*R)(const char *, const char *);
int rename(const char *p, const char *q) { if (hit()) { errno = EIO; return -1; } return NEXT(R, "rename")(p, q); }
"""


def sweep(command, old, new, copies, stays=None):
    """How many runs went wrong. `command(name)` is the command that changes the file of that name from `old` to `new`,
    `copies` are the endings of the files that may stand beside it when it was cut off, `stays` the one of a copy that is asked for."""
    runs = bad = 0
    ends = collections.Counter()
    with tempfile.TemporaryDirectory(prefix="fault-") as d:
        with open(d + "/f.c", "w") as f:
            f.write(CODE)
        subprocess.run(["cc", "-shared", "-fPIC", "-o", d + "/f.so", d + "/f.c", "-ldl"], check=True)
        name = d + "/fault.txt"
        for how in ("error", "all", "kill"):
            well = 0
            for at in range(1, 400):
                with open(name, "wb") as f:
                    f.write(old)
                os.chmod(name, 0o751)
                env = dict(os.environ, LD_PRELOAD=d + "/f.so", FAULT_AT=str(at), FAULT_HOW=how)
                p = subprocess.run(command(name), env=env, capture_output=True)
                with open(name, "rb") as f:
                    now = f.read()
                kept = {}
                for e in copies + ([stays] if stays else []):
                    if os.path.exists(name + e):
                        with open(name + e, "rb") as f:
                            kept[e] = f.read()
                        os.remove(name + e)
                left = [e for e in kept if e != stays]
                runs += 1
                ends[(how, p.returncode, "old" if now == old else "new" if now == new else "part", " ".join(kept) or "none")] += 1
                fine = os.stat(name).st_mode & 0o777 == 0o751 and (now in (old, new) or old in kept.values())
                if stays in kept:
                    fine = fine and kept[stays] == old
                if p.returncode == 0:
                    fine = fine and now == new and not left and (stays is None or stays in kept)
                elif p.returncode > 0:
                    told = [e for e in copies if e.encode() in p.stderr]
                    fine = fine and p.stderr != b"" and (now == old or told) and all(e in told for e in left)
                if not fine:
                    bad += 1
                    print(how, at, p.returncode, now == old, now == new, {e: len(t) for e, t in kept.items()}, p.stderr)
                well = well + 1 if p.returncode == 0 else 0
                if well == (10 if how == "error" else 1):  # no step of that number is left
                    break
    for k, n in sorted(ends.items()):
        print("%s: end %d, the file is %s, beside it %s: %d" % (*k, n))
    print("%d runs, %d bad" % (runs, bad))
    return bad
