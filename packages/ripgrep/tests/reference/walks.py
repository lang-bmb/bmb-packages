#!/usr/bin/env python3
"""walks.py OURS RG SEED N: N directories drawn at random with .gitignore, .ignore and .rgignore files in them, and which
files `--files` names in both programs. Lines where the origin is known to read a pattern otherwise are not drawn (ORIGIN.md)."""
import os, random, re, shutil, subprocess, sys, tempfile

OURS, RG, S, N = os.path.abspath(sys.argv[1]), os.path.abspath(sys.argv[2]), int(sys.argv[3]), int(sys.argv[4])
R = random.Random(S)
TOP = os.path.realpath(tempfile.mkdtemp(prefix='ripgrep-walks-'))
NAMES = ['a', 'b', 'ab', 'a.o', 'b.o', '.a', 'A', 'c', 'x y', '.b.o']
PARTS = ['a', 'b', 'c', '*', '?', '.', '.o', 'ab', '*.o', '**', '/', '[ab]', '[!a]', 'a*', '\\a', 'x y', 'A']


def line():
    while True:
        s = ''.join(R.choice(PARTS) for _ in range(R.choice([1, 1, 1, 2, 2, 3])))
        if not re.search(r'[^/]\*\*|\*\*[^/]|//|^/$', s):
            return R.choice(['', '', '', '!', '/', '!/']) * (s[0] != '/') + s + R.choice(['', '', '', '/', ' ']) * (s[-1] != '/')


def grow(d, k):
    for n in R.sample(NAMES, R.choice([2, 4, 5])):
        if k < 3 and R.random() < .45:
            os.mkdir(f'{d}/{n}')
            grow(f'{d}/{n}', k + 1)
        else:
            open(f'{d}/{n}', 'w').close()
    for n, p in (('.gitignore', .5), ('.ignore', .15), ('.rgignore', .08)):
        if R.random() < p:
            open(f'{d}/{n}', 'w').write('\n'.join(line() for _ in range(R.choice([1, 2, 3]))) + '\n')
    if R.random() < (.6 if k == 0 else .05):
        os.mkdir(f'{d}/.git')


bad = 0
for c in range(N):
    top = f'{TOP}/{c}'
    os.mkdir(top)
    grow(top, 0)
    ds = [d for d, _, _ in os.walk(top) if '.git' not in d.split('/')]
    for _ in range(4):
        at = R.choice(ds)
        a = [o for o, p in (('-.', .3), ('--no-ignore', .1), ('-g=!*.o', .1), ('-g=*.o', .1)) if R.random() < p]
        a += R.choice([[], [], ['.'], ['..'], [os.path.relpath(R.choice(ds), at)], [R.choice(ds)], ['../' + os.path.basename(at)]] if at != top else [[], ['.'], [R.choice(ds)]])
        env = dict(os.environ, PWD=at, HOME=TOP, XDG_CONFIG_HOME=TOP)
        x = subprocess.run([OURS, '--files', *a], cwd=at, env=env, capture_output=True)
        y = subprocess.run([RG, '-j1', '--no-config', '--files', '--sort', 'path', *a], cwd=at, env=env, capture_output=True)
        if x.stdout != y.stdout:
            bad += 1
            if bad < 6:
                u, v = set(x.stdout.decode().split('\n')), set(y.stdout.decode().split('\n'))
                print(at, a, 'only ours', sorted(u - v)[:4], 'only the origin', sorted(v - u)[:4])
    if bad == 0:
        shutil.rmtree(top)
print(N * 4, 'walks,', bad, 'answered otherwise')
