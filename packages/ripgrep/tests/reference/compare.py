#!/usr/bin/env python3
"""compare.py OURS RG SEED N: N command lines drawn at random over small directories, standard input and files that
are not there, answered by both programs; prints those with another answer or another end. The command lines on
which the origin is known to differ (ORIGIN.md) are not drawn."""
import os, random, subprocess, sys, tempfile

OURS, RG, S, N = os.path.abspath(sys.argv[1]), os.path.abspath(sys.argv[2]), int(sys.argv[3]), int(sys.argv[4])
R = random.Random(S)
os.chdir(tempfile.mkdtemp(prefix='ripgrep-compare-'))
WORDS = ['a', 'b', 'A', '_', '1', ' ', '-', 'foo', 'Foo', 'bar', '한', 'é', '.', '\t', 'x']
BY = ['-', '', '<$0>', '$1', '[$2|$1]', '${1}x', '$n', '${n}$$', '$1x', '$', '${', '${1', '$3$9', 'é']
PLAIN = [x for x in WORDS if x.isascii()]
FILES = ['a.txt', 'b.rs', '.hid', 'd/c.txt', 'd/e/f.rs', 'd/.h/g.txt', 'z']
ITEMS = ['a', 'b', 'fo*', 'foo', '[ab]', '[^a]', '.', '^', '$', '\\ba', 'x?', '(?:a|foo)', '(a|ab)', '(a)?(b)', '(?P<n>[ab])', '(?P<N>o)', '\\x41', '\\x{6F}', '(o|(f))+', '\\d', '\\w+', '\\s', '한', 'é+',
         '[가-힣]', '\\.', 'A', '', 'b$', '^a', '\\W', 'B', '-', '_']
GLOBS = ['*.rs', '!*.rs', '*.txt', '!e', 'd/*.txt', 'd/**', '!d/e', '/a.txt', '?', '[a-c]*']
ASCII = [('\\W', '[^[:word:]]'), ('\\w', '[[:word:]]'), ('\\b', '(?-u:\\b)'), ('\\d', '[0-9]')]
for d in ('d/e', 'd/.h'):
    os.makedirs(d)


def text(wide):
    n = R.choice([0, 1, 3, 8, 20])
    t = '\n'.join(''.join(R.choice(WORDS if wide else PLAIN) for _ in range(R.randrange(8))) for _ in range(n))
    return t + ('\n' if n and (not wide or R.random() < .7) else '')


def pattern(fixed):
    if fixed:
        return R.choice(['a', '.', 'a.', 'foo', '', '(', '\\', 'A', '한'])
    return ''.join(R.choice(ITEMS) for _ in range(R.choice([1, 1, 1, 2, 2, 3])))


bad = 0
for c in range(N):
    wide = c // 20 % 2
    if c % 20 == 0:
        for f in FILES:
            open(f, 'w').write(text(wide))
    a = [o for o, p in (('-i', .15), ('-S', .1), ('-w', .15), ('-x', .08), ('-v', .15), ('-n', .3), ('-H', .1), ('-I', .1), ('-o', .2), ('-.', .1), ('-F', .15)) if R.random() < p]
    fixed = '-F' in a
    m = R.random()
    if m < .4:
        a.append(R.choice(['-c', '--count-matches', '-l', '--files-without-match', '-q']))
    elif m < .7:
        a += [o + str(R.randrange(4)) for o in R.sample(['-A', '-B', '-C'], R.choice([1, 1, 2]))]
    if R.random() < .15:
        a.append('-m' + str(R.randrange(4)))
    if R.random() < .2:
        a.append('--glob=' + R.choice(GLOBS))
    if R.random() < .3:
        a.append('--replace=' + R.choice(BY))
    R.shuffle(a)
    if wide:
        a = [v for v in a if v not in ('-w', '-o', '--count-matches')]
    if '-v' in a:
        limited = any(v[:2] == '-m' for v in a)
        a = [v for v in a if v != '-o' and not (limited and v[:2] in ('-A', '-B', '-C'))]
    for _ in range(R.choice([1, 1, 1, 1, 2])):
        p = pattern(fixed)
        if wide and any(v[:10] == '--replace=' for v in a):
            p = R.choice(['a', '한', 'foo']) if fixed else R.choice(['a', '[가-힣]', '(o+)', '(?P<n>[ab])', '(.)(.)', '한(.)?'])
        a += ['-e', p if fixed or p.count('?P<') < 2 and not any('?P<' in v for v in a) else 'a']
    paths = R.sample(['a.txt', 'b.rs', 'd', '.', 'z', 'd/', './d/e', '-', 'nofile'], R.choice([1, 1, 1, 2, 3]))
    given = text(wide).encode()
    b = list(a)
    if not fixed:
        for x, y in ASCII:
            b = [v.replace(x, y) for v in b]
    x = subprocess.run([OURS, *a, *paths], input=given, capture_output=True)
    y = subprocess.run([RG, '-j1', '--no-ignore', '--no-config', '--sort', 'path', *b, *paths], input=given, capture_output=True)
    if (x.returncode, x.stdout) != (y.returncode, y.stdout):
        bad += 1
        if bad < 6:
            print(a, paths, x.returncode, y.returncode, x.stdout[:200], y.stdout[:200], y.stderr[:120])
print(N, 'command lines,', bad, 'answered otherwise')
