#!/usr/bin/env python3
"""cases.py RG > ../reference.txt: what ripgrep 16.0.0 answers on standard input to command lines drawn at random, and
to one for each option. Left out are the command lines where the origin is known to answer otherwise (ORIGIN.md)."""
import os, random, subprocess, sys, tempfile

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
    r = subprocess.run([RG, '-j1', '--no-config', *a, *([] if args[-1:] in (['-e'], ['-']) else ['-'])], input=text.encode(), capture_output=True)
    code = r.returncode
    out = b'' if code == 2 else r.stdout
    print('run|' + esc('\x02'.join(args).encode() + b'\x01' + text.encode()) + '|' + esc(out + b'exit %d\n' % code))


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
