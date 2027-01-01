#!/usr/bin/env python3
"""compare.py DRIVER SEED N: N .gitignore files drawn at random, each asked of every path of a small tree drawn at random,
by the driver and by `git check-ignore`; prints those with another answer. With - for DRIVER it writes ../reference.txt
instead: what git answers. Not drawn is what is known to be answered otherwise (ORIGIN.md)."""
import os, random, re, subprocess, sys, tempfile

D, S, N = sys.argv[1], int(sys.argv[2]), int(sys.argv[3])
R = random.Random(S)
TOP = tempfile.mkdtemp(prefix='ignore-compare-')
NAMES = ['a', 'b', 'ab', 'a.b', '.a', 'A', 'a b', '[a]', '-', '!a', '#a', 'a\\', 'a*', 'aab', 'c', 'b.c', '^', ']', ' ']
FEW = ['a', 'b', 'c', '*', '?', '.', 'ab', 'a*', '**', '/', '[ab]', '[!a]']
MORE = ['[^b]', '[a-c]', '[]a]', '[a\\]]', '\\a', '\\*', '\\!', '\\#', '\\ ', ' ', '#', '!', '[[:alpha:]]', '[[:punct:]]', '[a-', '[', '\\', '-',
        '[!-a]', '[a-]', '[--a]', '[]-a]', '[^[:lower:]]', '***', '/**/', '**/', '/**', 'A', '[\\a-\\c]', '^', ']', '[^]a]', '[[:x:]]', '[!]', '[z-a]',
        '[^z-a]', '[[:a]', '[[a]', '[!!]', '[!-]', '[!-~]', '[]!-]', '[a/b]', '\\/']
ENV = dict(os.environ, GIT_CONFIG_NOSYSTEM='1', HOME=TOP, GIT_CONFIG_GLOBAL='/dev/null')


def grow(d, k):
    o = []
    for n in R.sample(NAMES, R.choice([3, 5, 7])):
        if k < 3 and R.random() < .45:
            os.mkdir(d + n)
            o += [d + n + '/', *grow(d + n + '/', k + 1)]
        else:
            open(d + n, 'w').close()
            o.append(d + n)
    return o


def line():
    while True:
        s = ''.join(R.choice(FEW if R.random() < .6 else FEW + MORE) for _ in range(R.choice([1, 1, 2, 2, 3, 4])))
        s = R.choice(['', '', '', '!', '/', '!/']) + s + R.choice(['', '', '', '/', ' ', '/ ', '\r'])
        if not re.match(r'!?/?[^*?\[\\]*[^*?\[\\/]\*\*', s):
            return s


def esc(b):
    return ''.join({92: '\\\\', 10: '\\n', 124: '\\x7c'}.get(c) or (chr(c) if 32 <= c < 127 else f'\\x{c:02x}') for c in b)


def tree(k):
    while True:
        d = f'{TOP}/{k}'
        k += '+'
        os.mkdir(d)
        os.chdir(d)
        ps = grow('', 0)
        if 12 <= len(ps) <= (40 if D == '-' else 200):
            subprocess.run(['git', 'init', '-q', '.'], env=ENV)
            open('.git/info/exclude', 'w').close()
            return ps


def git(g, ps):
    open('.gitignore', 'w', newline='').write(g)
    y = subprocess.run(['git', '-c', 'core.ignorecase=false', 'check-ignore', '--no-index', '-z', '--stdin'],
                       input='\0'.join(p.rstrip('/') for p in ps).encode() + b'\0', capture_output=True, env=ENV)
    assert y.returncode < 2, y.stderr
    out = set(y.stdout.decode().split('\0'))
    return ''.join(('-' if p.rstrip('/') in out else '+') + p + '\n' for p in ps).encode()


if D == '-':
    print('# Written by tests/reference/compare.py: a .gitignore, \\x01, paths | - before each that git leaves out, + before each that it keeps')
    ps = tree('table')
    one = [chr(c) for c in range(2, 127) if chr(c) not in '\n./:']
    for n in ('alnum', 'alpha', 'blank', 'cntrl', 'digit', 'graph', 'lower', 'print', 'punct', 'space', 'upper', 'xdigit', 'word'):
        print('|' + esc(f'[[:{n}:]]'.encode() + b'\1' + '\n'.join(one).encode()) + '|' + esc(git(f'[[:{n}:]]', one)))
    for g in ('[z-a]', '[!z-a]', '[^z-a]', '[!!]', '[!]', '[!-]', '[-!]', '[]-]', '[]!-]', '[]!]', '[!]!-]', '[ -~]', '[!#-,]', '[+-]', '[,-.]', '[\\]-a]', '[[-^]', '[!--]', '[a-c-e]', '[--/]', '[^]-a]'):
        print('|' + esc(g.encode() + b'\1' + '\n'.join(one).encode()) + '|' + esc(git(g, one)))
    deep = ['a', 'a/b', 'a/c/b', 'a/c/d/b', 'x/a/b', 'x/a/c/b', 'ab', 'a  ', 'a b', 'ac/b', 'a/b/c']
    for g in ('a/**/b', '/a/**/b', 'a/**', '**/b', '**/a/b', 'x/**/b', 'a/*/b', '/**/c', 'a/***/b', '**/c/**', 'a  ', 'a   ', 'a\\ \\ ', 'a \\ ', 'a b  ', '!a', 'a\n!a/b', 'a/*\n!a/b', '**\n!b', '\ufeff', '\ufeffa', '\ufeff#a', '#a', '\\#a', '', 'a\r', 'a\r\n!a', 'a/\r', '/', '//', '!', '\\'):
        print('|' + esc(g.encode() + b'\1' + '\n'.join(deep).encode()) + '|' + esc(git(g, deep)))
bad = 0
for c in range(N):
    if c % 50 == 0:
        ps = tree(str(c))
    g = R.choice(['', '', '', '\ufeff']) + '\n'.join(line() for _ in range(R.choice([1, 1, 2, 3, 5]))) + R.choice(['\n', ''])
    given, want = g.encode() + b'\1' + '\n'.join(ps).encode() + b'\n', git(g, ps)
    if D == '-':
        print('|' + esc(given) + '|' + esc(want))
    elif subprocess.run([D], input=given, capture_output=True).stdout != want:
        bad += 1
        if bad < 8:
            print(repr(g))
if D != '-':
    print(N, 'files,', bad, 'answered otherwise')
