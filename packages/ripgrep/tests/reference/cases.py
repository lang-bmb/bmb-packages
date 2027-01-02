#!/usr/bin/env python3
"""cases.py RG > ../reference.txt: what ripgrep 16.0.0 answers on standard input to command lines drawn at random, and
to one for each option. Left out are the command lines where the origin is known to answer otherwise (ORIGIN.md)."""
import os, posixpath, random, re, subprocess, sys, tempfile

RG = sys.argv[1]
R = random.Random(119)
TEXTS = ['', '\n', 'a', 'a\n', 'foo\nbar\n\nfoo bar\nBaz_1 a-b\nx1 2027-01-01\n한글 é\n.hid\nFOO\n',
         'a1 a2\nb\nc\nd\na3\ne\nf\ng\nh\na4\na5\ni\n', 'z a\r\nq\r\n', 'ab\0a\nq a\n']
ONE = ['-c', '-l', '-q', '-o', '-v', '-i', '-S', '-w', '-x', '-n', '-N', '-H', '-I', '-a', '--count-matches', '--files-without-match',
       '-F', '-A1', '-B1', '-C1', '-m1', '-m0', '--context=2', '--nope', '-Ax', '-e']
LONG = ['--count', '--files-with-matches', '--quiet', '--only-matching', '--invert-match', '--ignore-case', '--smart-case', '--word-regexp',
        '--line-regexp', '--line-number', '--no-line-number', '--with-filename', '--no-filename', '--text', '--fixed-strings', '--after-context=1',
        '--before-context=1', '--max-count=2', '--regexp=q', '--case-sensitive', '--hidden']
PATS = ['a', 'foo', 'A', '', '^', 'o+', '[0-9]', 'a|b', '(', '\\ba', 'a.', '^$', 'z', '\\n', '.', '$', '한.', '\\.', '-']


def esc(b, bar=True):
    o = ''
    for c in b:
        o += {92: '\\\\', 10: '\\n', 124: '\\x7c'}.get(c) or (chr(c) if 32 <= c < 127 else f'\\x{c:02x}')
    return o


def case(args, text):
    a = [v.replace('\\b', '(?-u:\\b)') for v in args]
    r = subprocess.run([RG, '-j1', '--no-config', *a, *([] if args[-1:] in (['-e'], ['-']) else ['-'])], input=text if isinstance(text, bytes) else text.encode(), capture_output=True)
    code = r.returncode
    out = b'' if code == 2 else r.stdout
    print('run|' + esc('\x02'.join(args).encode() + b'\x01' + (text if isinstance(text, bytes) else text.encode())) + '|' + esc(out + b'exit %d\n' % code))


print('# Written by tests/reference/cases.py: arguments with \\x02 between them, \\x01, a text | what ripgrep 16.0.0 prints, and how it ends')
for t in TEXTS[:6]:
    for o in ONE + LONG:
        for p in ('a', 'foo'):
            case([o] + ([] if o == '-e' else ['-e', p]), t)
for p in PATS:
    for t in TEXTS[:7]:
        case(['-n', '-e', p], t)
for a in (['a'], ['-c', 'a'], ['-a', 'a'], ['-H', 'q'], ['-l', 'a']):
    case(a, TEXTS[7])
for a in (['-o', '-e', 'a', '-e', 'ab'], ['-o', '-e', 'ab', '-e', 'a'], ['-o', '-e', 'o', '-e', 'f|foo'], ['-o', '-w', '-e', 'fo', '-e', 'foo'],
          ['-c', '-e', '\\\\n'], ['-c', '-e', '\\\\\\n'], ['-F', '-c', '\\n'], ['-h', 'a']):
    if a[0] != '-h':
        case(a, 'abab foo\n\\n\\\n')
for a in (['a'], ['-c', 'a'], ['-a', '-c', 'a']):
    case(a, '\0a\nb\n')
for m in ('-m1', '-m2', '-m3'):
    for c in ('-A1', '-A2', '-A4', '-B1', '-C1', '-C3'):
        for p in ('a', '^[a-d]'):
            case([m, c, '-n', p], TEXTS[5])
for a in (*([m, 'b'] for m in ('-c', '-l', '-q', '--count-matches', '--files-without-match')), ['b', '-'], ['-n', '-F', 'b', '-'], ['-e', 'b', '-'], ['-e', 'zz', '-c', '-']):
    case(a, 'b\n-\n')
CASES = ['a', '\\.', '\\W', '\\D', 'A', '^', '\\^', 'Foo', '\\.a', '\\.A', '\\[', '\\{', '', '[a]', '[A]', '\\{A', '\\`']
for p in CASES:
    for q in CASES:
        case(['-S', '-n', '-e', p, '-e', q], 'a\nA\n.\n.a\n.A\nfoo\nFoo\n^ [ {\n')
GLOBS = ['*.rs', '!*.rs', '*.txt', '!e', 'd/*.txt', 'd/**', '!d/e', '/a.txt', '?', '[a-c]*', '/*.txt', '.*', '!.hid', '*', '!/d', '**/f.rs', 'e', '!d/e/*',
         '/d/*/f.rs', '', '!', '/', 'd/', '{a,b}', '[']
NAMES = ['.hid', 'a.txt', 'b.rs', 'd/.h/g.txt', 'd/c.txt', 'd/e/f.rs', 'd/e/z', 'z']
top = tempfile.mkdtemp(prefix='ripgrep-cases-')
for f in NAMES:
    os.makedirs(os.path.dirname(f'{top}/{f}'), exist_ok=True)
    open(f'{top}/{f}', 'w').close()
for k in range(len(GLOBS) * 12):
    g = [GLOBS[k // 2]] if k < 2 * len(GLOBS) else R.sample(GLOBS[:19], R.choice([2, 2, 3]))
    a = ['--files', *(['-.'] if k % 2 else []), *['--glob=' + x for x in g]]
    r = subprocess.run([RG, '-j1', '--no-config', '--no-ignore', '--sort', 'path', *a], cwd=top, capture_output=True)
    if g[0] in GLOBS[19:]:
        r.stdout = b'exit 2\n'
    print('walk|' + esc('\x02'.join(a).encode() + b'\x01' + ('\n'.join(NAMES) + '\n').encode()) + '|' + esc(r.stdout))
# What the files of ignore rules leave out: the names of a tree, then after \x03 the name of each such file, \x02 and its text.
PARTS = ['a', 'b', '*', '?', '.o', '*.o', '**', '/', '[ab]', '[!a]', 'a*', 'd', 'd/', '.a']
TREE = ['.a', 'a', 'a.o', 'b', 'd/.a', 'd/a', 'd/b.o', 'd/d/a', 'd/d/b.o', 'd/d/d/a.o', 'e/a', 'e/b', 'e/d/a']


def rule():
    while True:
        s = ''.join(R.choice(PARTS) for _ in range(R.choice([1, 1, 2, 3])))
        if not re.search(r'[^/]\*\*|\*\*[^/]|//|^/', s):
            return R.choice(['', '', '!', '/', '!/']) + s


for k in range(260):
    top = tempfile.mkdtemp(prefix='ripgrep-cases-')
    for f in TREE:
        os.makedirs(os.path.dirname(f'{top}/{f}'), exist_ok=True)
        open(f'{top}/{f}', 'w').close()
    held = {}
    for d in ('', 'd/', 'd/d/', 'e/'):
        for n, p in (('.gitignore', .6), ('.ignore', .25), ('.rgignore', .15)):
            if R.random() < p:
                held[d + n] = '\n'.join(rule() for _ in range(R.choice([1, 1, 2, 3]))) + '\n'
                open(f'{top}/{d}{n}', 'w').write(held[d + n])
        if R.random() < (.8 if d == '' else .08):
            held[d + '.git'] = ''
            os.mkdir(f'{top}/{d}.git')
    a = ['--files', *(['-.'] if k % 4 == 1 else []), *(['--no-ignore'] if k % 13 == 2 else []), *(['--glob=' + R.choice(['*.o', '!a', 'd', '!*.o'])] if k % 5 == 3 else [])]
    names = TREE + [x for x in held if x[-4:] != '.git']
    names.sort(key=lambda x: x.split('/'))
    r = subprocess.run([RG, '-j1', '--no-config', '--sort', 'path', *a], cwd=top, capture_output=True, env=dict(os.environ, HOME=top))
    want = set(r.stdout.decode().split('\n'))
    text = ''.join(x + '\n' for x in names) + ''.join(f'\x03{x}\x02{y}' for x, y in held.items())
    print('walk|' + esc('\x02'.join(a).encode() + b'\x01' + text.encode()) + '|' + esc(''.join(x + '\n' for x in names if x in want).encode()))
for here in ('', '/', '/a', '/a/b', '/a/b/', '/a//b'):
    for p in ('', '.', '..', './', '../', 'c', './c', '../c', '../../c', '../../../c', 'c/..', 'c/../d', 'c//d/', 'c/./d', '...', '.c', '..c', 'cc', '/', '/c', '/c/', '/c/../d', '//c', '/..', '/../c', 'c/d/../..'):
        print('full|' + esc(here.encode() + b'\x01' + p.encode()) + '|' + esc(posixpath.normpath('/' + posixpath.join(here, p)).strip('/').join(['/', '']).encode() if posixpath.normpath('/' + posixpath.join(here, p)).strip('/') else b''))
n = 0
while n < 700:
    a = [o for o in ('-i', '-S', '-w', '-v', '-n', '-H', '-o', '-F', '-x') if R.random() < .2]
    if '-v' in a and '-o' in a or '-w' in a and '-x' in a:
        continue
    if R.random() < .3:
        a.append(R.choice(['-c', '--count-matches', '-l', '--files-without-match', '-q']))
    elif R.random() < .5:
        a.append(R.choice(['-A', '-B', '-C']) + str(R.randrange(4)))
    if R.random() < .15 and not ('-v' in a and a[-1][:2] in ('-A', '-B', '-C')):
        a.append('-m' + str(R.randrange(1, 4)))
    k = R.choice([1, 1, 1, 2])
    for _ in range(k):
        a += ['-e', R.choice(PATS if k == 1 else [p for p in PATS if p != '\\n'])]
    t = R.choice([x for x in TEXTS[:6] if x.isascii() or not ({'-o', '-w', '--count-matches'} & set(a))])
    if t and t[-1] != '\n' and {'-o', '--count-matches'} & set(a):
        continue
    case(a, t)
    n += 1
BY = ['-', '', '<$0>', '$1', '[$2|$1]', '${1}x', '$n', '${n}$$', '$1x', '$', '${', '${1', '$3$9', 'é', '$é', '${1-}', '$00', '${01}', '$_', '$$1', '$99999999999999999999']
WITH = ['a', '(o)(o)?', '(?P<n>[ab])', '(x)|(?<n>a)|b', 'foo', '[0-9]+-([0-9]+)', '(?:a)', '^(.)', '(?i)(F)oo', '.']
TEXT = 'foo\nbar\n\nfoo bar\nBaz_1 a-b\nx1 2027-01-01\nFOO\n'
for b in BY:
    for p in WITH:
        case(['-r', b, '-e', p], TEXT)
for o in ('-o', '-v', '-c', '-l', '-n', '-w', '-x', '-C1', '-m1', '-S', '-H'):
    for p in WITH:
        case([o, '--replace=[$1$n]', '-e', p], TEXT)
for b in BY:
    case(['--replace=' + b, '-F', '-e', 'a'], 'a한 b\n')
    case(['--replace=' + b, '-e', '(o)', '-e', '(?P<n>a)', '-e', '(b)(.)'], TEXT)
case(['-r'], TEXT)
case(['-r', 'b', '-r', 'c', '-e', 'a'], TEXT)
for p in ('(?P<N>a)', '(?P<N>A)', '\\x41', '\\x61', '\\x{41}', '\\x{4a}', '\\x4A', '\\x5A', '\\x5B', '\\x{4B}', '\\x4B', '\\x6A', '\\x6a', '\\x412', '\\x61A', '[(?A]', '(?U)a'):
    case(['-S', '-n', '-e', p], 'a\nA\nj\nJ\nk\nK\nZ\nz\n[\nA2\na2\naA\n(\n')
for c in range(32, 128):
    c = chr(c)
    w = c if c.isalnum() or c == '_' else 'n'
    case(['-r', f'$1{c}|${w}{c}|${{{c}}}|${c}1|${{1{c}}}', '-e', f'(?P<{w if not w.isdigit() else "n"}>a)(b)?'], 'ab\n')
for a in (['(?P<n>a)', '(?P<n>b)'], ['(?P<n>a)', '(?P<n>a)'], ['(?P<n>a)', '(?P<m>b)'], ['a', '(?<n>o)', '(?P<n>b)'], ['(a)', '(a)', '(?P<m>b)']):
    case([v for p in a for v in ('-e', p)] + ['-r', '[$n$m$2]'], TEXT)
for t in (b'\xc1\x81\n', b'x\xed\xa0\x80\n', b'\xf4\x90\x80\x80A\n', b'a\xff\nA\xfe\n'):
    for p in ('A', '^A', 'a', '[A-Z]'):
        for o in ('-c', '-o', '-rX'):
            case([o, '-e', p], t)

# Letters looked for before the lines are read: as they are, in both cases, and of more than one byte
Q = random.Random(122)
A = ['a', 'A', 'b', 'B', 'k', 'K', 's', 'z', 'Z', 'x', ' ', '1', '@', '[', '`', '{', '한', '글', '핝', '😀', '\u00a1', '\u00e1']
def word(n): return ''.join(Q.choice(A) for _ in range(n))
for _ in range(320):
    lines = [word(Q.randrange(0, 12)) for _ in range(Q.randrange(1, 9))]
    line = Q.choice(lines); i = Q.randrange(len(line) + 1); lit = line[i:i + Q.randrange(1, 6)] or 'a'
    if Q.random() < .5: lit = ''.join(c.swapcase() if c.isascii() and Q.random() < .5 else c for c in lit)
    lit = re.escape(lit).replace('\\@', '@').replace('\\`', '`').replace('\\ ', ' ')
    p = Q.choice(['{}', '(?i){}', '(?i)x*{}', '({})+b?', '(?i)[ab]{}', 'a|{}', '{}.' + Q.choice('abx1'), '(?i:{})' + Q.choice('abx1'), '(?i)^{}', '(?i)(?:{}|ab)', '{}$']).replace('{}', lit)
    case(Q.sample(['-n', '-o', '-v', '-c'], Q.randrange(0, 3)) + ['-e', p], '\n'.join(lines) + Q.choice(['', '\n']))

# Several texts looked for at once: what one of a few patterns, or one side of an alternation, must have
Q = random.Random(123)
A = ['a', 'b', 'c', 'd', 'x', ' ', '1', '한', '글']
for _ in range(320):
    lines = [word(Q.randrange(0, 12)) for _ in range(Q.randrange(1, 9))]
    def lit():
        line = Q.choice(lines); i = Q.randrange(len(line) + 1)
        return line[i:i + Q.randrange(1, 6)] or 'a' if Q.random() < .5 else word(Q.randrange(1, 6))
    def alt(): return '|'.join(lit() for _ in range(Q.randrange(2, 7)))
    def pat():
        p = Q.choice(['{}', '({})', '(?:{})+', 'x*({})', '({})?b', '({})[ab]', '[ab](?:{})c', '^(?:{})', '(?:{})$', '(({})|({}))c', '(?i){}', '({}).({})', lit()])
        while '{}' in p: p = p.replace('{}', alt(), 1)
        return p
    plain = Q.random() < .25
    a = ['-F'] * plain + [v for _ in range(Q.choice([1, 1, 2, 3, 5])) for v in ('-e', lit() if plain else pat())]
    case(Q.sample(['-n', '-o', '-v', '-c', '-i'], Q.randrange(0, 3)) + a, '\n'.join(lines) + Q.choice(['', '\n']))

# Patterns that can begin almost everywhere and have no text to go by: all attempts are followed at once
Q = random.Random(127)
A = ['a', 'e', 'q', 'z', 'Z', '1', '_', ' ', ' ', '(', '\n', '\n', '한', 'é']
W = ['(?-u:\\w)+', '(?-u:\\w)', '[a-z]+', '[a-zA-Z_ ]+', '.', '.*', '.+?', '[^a]', ' ', 'e', '(?:a|q)+', '[a-z]{2,3}', '[^ \\n]+', '[가-힣]?', '(?:1|_)*']
for _ in range(300):
    t = ''.join(Q.choice(A) for _ in range(Q.choice([6, 30, 120])))
    p = Q.choice(['[a-z]', '(?-u:\\w)', '.', '[a-zA-Z_ ]']) + ''.join(Q.choice(W) for _ in range(Q.randrange(1, 5)))
    case(Q.sample(['-n', '-o', '-v', '-c', '-i'], Q.randrange(0, 3)) + ['-e', p], t)

# Two bytes side by side that every match has, looked for before the rest of the pattern
Q = random.Random(128)
A = ['a', 'e', 'Z', '1', '2', '9', ' ', ' ', '-', ':', '_', '\n', '한', 'é']
W = ['(?-u:\\w)+', '(?-u:\\w)', '.*', '[a-z]+', '[0-9]+', '[0-9]', '[0-9]{2}', '(?:[0-9]+ )+', ' ', '(?:[0-9]|Z)', '(?: [0-9])+', '(?:[0-9][A-Z]|[0-9]-)', '[0-9]?', '-']
for _ in range(300):
    t = ''.join(Q.choice(A) for _ in range(Q.choice([6, 30, 80, 200])))
    p = ''.join(Q.choice(W) for _ in range(Q.randrange(1, 5)))
    a = Q.sample(['-n', '-o', '-v', '-c', '-i'], Q.randrange(0, 3))
    if '-o' in a:
        t = ''.join(c for c in t if c.isascii())
    case(a + ['-e', p], t)

# Patterns that look at places (`^`, `$`, `\b`, -w, -x): a table tells whether a line has a match
Q = random.Random(129)
A = ['a', 'e', 'f', 'i', 'q', '1', '2', ' ', ' ', '_', ':', '\n', '\n', 'Z', '한', 'é']
W = ['(?-u:\\w)+', '(?-u:\\w)', '.*', '.', '[a-z]+', '[0-9]+', '[0-9]?', ' ', 'if', 'q', '_', '[A-Z]', '(?:a|q1)', '(?:[0-9]+ )+', ' *', '(a|e_)']
for _ in range(300):
    t = ''.join(Q.choice(A) for _ in range(Q.choice([6, 30, 80, 200])))
    L = ['^', '$', '(?-u:\\b)', '(?-u:\\b)', '(?-u:\\B)']
    p = Q.choice(['', '', '^']) + ''.join(Q.choice(L) if Q.random() < .3 else Q.choice(W) for _ in range(Q.randrange(1, 6))) + Q.choice(['', '', '$'])
    a = Q.sample(['-n', '-o', '-v', '-c', '-i'], Q.randrange(0, 3)) + Q.choice([[], [], ['-w'], ['-x']])
    if '-o' in a or '-w' in a or 'B' in p:
        t = ''.join(c for c in t if c.isascii())
    if '-o' in a:
        t += '\n'
    case(a + ['-e', p], t)

# The same in texts long enough to be read at four places at once
Q = random.Random(130)
V = ['alpha', 'beta', 'x1', '42', '7', 'the', 'fn', 'end;', 'a_b', 'Z9', '(', ')', ',', '#', 'if', '한글', 'é']
W = ['(?-u:\\w)+', '[0-9]+', '[a-z]+', ' ', '.*', 'end', 'Z', '_', ';', '[(),]', 'x1?', ' *']
for _ in range(60):
    v = V if Q.random() < .4 else V[:-2]
    t = '\n'.join(' '.join(Q.choice(v) for _ in range(Q.randrange(0, 9))) for _ in range(Q.choice([60, 150, 260])))
    p = Q.choice(['^', '(?-u:\\b)', '']) + ''.join(Q.choice(W) for _ in range(Q.randrange(1, 5))) + Q.choice(['$', '$', '(?-u:\\b)'])
    a = [Q.choice(['-c', '-n', '-m3'])] + Q.choice([[], ['-x'], ['-w']])
    case(a + ['-e', p], t if Q.random() < .5 else t + '\n')
