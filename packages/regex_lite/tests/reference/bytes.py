#!/usr/bin/env python3
"""bytes.py: the lines of ../bytes.txt from "Drawn" on. Texts that are not UTF-8, where the origin takes none: a
character is what Python's decoder takes as one, and a byte that it does not take stands alone."""
import random

R = random.Random(80)
P = [(b'a', 'a'), (b'1', '1'), (b' ', ' '), ('é'.encode(), 'é'), ('한'.encode(), '한'), ('😀'.encode(), '😀')] + [(b, None) for b in (b'\x80', b'\xbf', b'\xff', b'\xc3', b'\xed\x95', b'\xf0\x9f\x98')]
SETS = {r'\D': lambda c: not (c and c in '0123456789'), r'\W': lambda c: not (c and c in 'a1'), '[^a]': lambda c: c != 'a', '.': lambda c: True, r'[^\s]': lambda c: c != ' '}


def chars(t):
    i, v = 0, []
    while i < len(t):
        for n in (1, 2, 3, 4):
            try:
                v.append((i, i + n, t[i:i + n].decode())); i += n; break
            except UnicodeDecodeError:
                continue
        else:
            v.append((i, i + 1, None)); i += 1
    return v


def show(b):
    return ''.join(chr(x) if 32 <= x < 127 and x not in (92, 124) else '\\\\' if x == 92 else '\\x%02x' % x for x in b)


print('# Drawn by tests/reference/bytes.py: characters that stand alone in texts that are not UTF-8')
for k in range(120):
    t = b''.join(R.choice(P)[0] for _ in range(R.randrange(1, 9)))
    p = list(SETS)[k % len(SETS)]
    print('find|%s\\x01%s|%s' % (show(p.encode()), show(t), ''.join('%d-%d\\n' % (a, b) for a, b, c in chars(t) if SETS[p](c))))
