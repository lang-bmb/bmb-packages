#!/usr/bin/env python3
"""Writes the table of the unit from what the origin says of every code point (`tests/reference`, 2 bytes each).

usage: table.py ALL > ../../src/unicode_category_rows.bmb
       table.py ALL --cases > ../cases.txt"""
import hashlib
import sys

NAMES = ["Cc", "Cf", "Cn", "Co", "Cs", "Ll", "Lm", "Lo", "Lt", "Lu", "Mc", "Me", "Mn", "Nd", "Nl", "No", "Pc", "Pd", "Pe", "Pf", "Pi", "Po", "Ps", "Sc", "Sk", "Sm", "So", "Zl", "Zp", "Zs"]


def rows(data):
    kinds = [data[i:i + 2] for i in range(0, len(data), 2)]
    return [(c, k) for c, k in enumerate(kinds) if c == 0 or k != kinds[c - 1]]


def runs(table, name):
    """What the ranges of a name are, by the table."""
    out = []
    for i, (c, k) in enumerate(table):
        end = table[i + 1][0] - 1 if i + 1 < len(table) else 0x10FFFF
        if k.startswith(name):
            if out and out[-1][1] == c - 1:
                out[-1][1] = end
            else:
                out.append([c, end])
    return out


def main():
    with open(sys.argv[1]) as f:
        data = f.read()
    table = rows(data)
    if len(sys.argv) > 2:
        print("# The category of a number, or the ranges of a name: how many, how many characters they hold, the first and the last | by what the origin says of every code point")
        near = sorted({x for c, _ in table[:: len(table) // 60] for x in (c - 1, c, c + 1) if x >= 0} | {0, 65, 0xD7FF, 0xD800, 0xDFFF, 0xE000, 0x10FFFF})
        print("|sum\\n|%s \\n" % " ".join(str(b) for b in hashlib.sha256(data.encode()).digest()))
        for c in near:
            print("|%d\\n|%s\\n" % (c, [k for s, k in table if s <= c][-1]))
        print("|1114112\\n|none\\n")
        for name in NAMES + ["C", "L", "M", "N", "P", "S", "Z"]:
            v = runs(table, name)
            print("|%s\\n|%d %d %d-%d %d-%d\\n" % (name, len(v), sum(b - a + 1 for a, b in v), *v[0], *v[-1]))
        for name in ["", "l", "LU", "Lx", "Luu", "A", "LC"]:
            print("|%s\\n|none\\n" % name)
        return
    n = len(table)
    print('''#[summary("Which general category each code point has (Unicode 16.0): the rows of the table, each from its number up to the next one's. `tests/reference/table.py` writes this unit. A contract names a row by `is_kind`, `is_last` or `is_start`, whose bodies name the table, so that the proof of a caller does not have to read it")]
mod unicode_category_rows {
    const KINDS: [u8; %d] = [%s];
    const STARTS: [u32; %d] = [%s];

    #[summary("The last code point of row i")]
    #[effects(pure)]
    #[uses(is_last, last)]
    fn end(i: usize) -> (r: u32)
        requires i < %d,
        ensures is_last(r, i),
    {
        if i == %d {
            return 1114111;
        }
        let n: u32 = STARTS[i + 1];
        if n == 0 {
            0
        } else {
            n - 1
        }
    }

    #[summary("The row that holds the code point c")]
    #[effects(pure)]
    #[uses(holds)]
    fn find(c: u32) -> (r: usize)
        requires c <= 1114111,
        ensures holds(r, c),
    {
        let mut a: usize = 0;
        let mut b: usize = %d;
        while b - a > 1
            invariant a < b, b <= %d, STARTS[a] <= c, b < %d ==> c < STARTS[b],
            decreases b - a,
        {
            let m: usize = a + (b - a) / 2;
            if STARTS[m] <= c {
                a = m;
            } else {
                b = m;
            }
        }
        a
    }

    spec fn holds(i: usize, c: u32) -> bool {
        i < %d && STARTS[i] <= c && (i < %d ==> c < STARTS[i + 1])
    }

    spec fn is_kind(r: u8, i: usize) -> bool {
        r == kind_at(i)
    }

    spec fn is_last(r: u32, i: usize) -> bool {
        r == last(i)
    }

    spec fn is_start(r: u32, i: usize) -> bool {
        r == start_at(i)
    }

    #[effects(pure)]
    #[uses(is_kind, kind_at)]
    fn kind(i: usize) -> (r: u8)
        requires i < %d,
        ensures is_kind(r, i),
    {
        KINDS[i]
    }

    #[effects(pure)]
    #[uses(is_start, start_at)]
    fn start(i: usize) -> (r: u32)
        requires i < %d,
        ensures is_start(r, i),
    {
        STARTS[i]
    }

    spec fn kind_at(i: usize) -> u8 {
        KINDS[i]
    }

    spec fn last(i: usize) -> u32 {
        if i == %d {
            1114111
        } else if STARTS[i + 1] == 0 {
            0
        } else {
            STARTS[i + 1] - 1
        }
    }

    spec fn start_at(i: usize) -> u32 {
        STARTS[i]
    }
}''' % (n, ", ".join(str(NAMES.index(k)) for _, k in table), n, ", ".join(str(c) for c, _ in table), n, n - 1, n, n, n, n, n - 1, n, n, n - 1))


main()
