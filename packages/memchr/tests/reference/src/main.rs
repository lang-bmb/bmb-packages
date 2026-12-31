//! What the origin crate answers. Each line of the input is a kind (`1`, `2`,
//! `3` bytes, `p` for two bytes in a row, or `t` for a text), what is looked for, a blank, and what is
//! searched. With `many N` it writes N lines to compare, with `cases` the
//! lines of tests/reference.txt.
use std::io::{Read, Write};

struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() >> 11) as usize % n
    }
}

fn add(out: &mut Vec<u8>, r: Option<usize>) {
    match r {
        None => out.extend_from_slice(b"- "),
        Some(i) => write!(out, "{i} ").unwrap(),
    }
}

fn sum(it: impl Iterator<Item = usize>) -> (usize, usize) {
    it.fold((0, 0), |(n, h), i| (n + 1, (h * 31 + i) % 1000003))
}

fn answer(line: &[u8], out: &mut Vec<u8>) {
    if line[0] == b'p' {
        // The origin has no such function: these are the places by definition.
        let (c, d, s) = (line[1], line[2], &line[4..]);
        let all = sum((0..s.len()).filter(|&i| s[i] == c && s.get(i + 1).map_or(true, |x| *x == d)));
        writeln!(out, "{} {}", all.0, all.1).unwrap();
        return;
    }
    let (kind, rest) = (line[0], &line[1..]);
    let n = if kind == b't' { rest.iter().position(|b| *b == b' ').unwrap() } else { (kind - b'0') as usize };
    let (p, s) = (&rest[..n], &rest[n + 1..]);
    let (first, last, all) = match kind {
        b'1' => (memchr::memchr(p[0], s), memchr::memrchr(p[0], s), sum(memchr::memchr_iter(p[0], s))),
        b'2' => (memchr::memchr2(p[0], p[1], s), memchr::memrchr2(p[0], p[1], s), sum(memchr::memchr2_iter(p[0], p[1], s))),
        b'3' => (memchr::memchr3(p[0], p[1], p[2], s), memchr::memrchr3(p[0], p[1], p[2], s), sum(memchr::memchr3_iter(p[0], p[1], p[2], s))),
        _ => {
            let f = memchr::memmem::Finder::new(p);
            (f.find(s), None, sum(f.find_iter(s)))
        }
    };
    add(out, first);
    if kind != b't' {
        add(out, last);
    }
    writeln!(out, "{} {}", all.0, all.1).unwrap();
}

fn text(r: &mut Rng, n: usize, letters: usize) -> Vec<u8> {
    let from = b"abcde etaoinXYZ/=:0189.-qz"[..letters].to_vec();
    let mut v: Vec<u8> = Vec::new();
    while v.len() < n {
        if v.len() > 3 && r.below(12) == 0 {
            // A piece again, so that texts overlap themselves.
            let a = r.below(v.len());
            let b = a + r.below(v.len() - a + 1);
            let piece = v[a..b].to_vec();
            for _ in 0..1 + r.below(4) {
                v.extend_from_slice(&piece);
            }
        } else {
            v.push(from[r.below(letters)]);
        }
    }
    v.truncate(n);
    v
}

fn case(r: &mut Rng) -> Vec<u8> {
    let letters = [1, 2, 3, 5, 26][r.below(5)];
    let n = [0, 1, 5, 20, 70, 200, 700][r.below(7)];
    let n = r.below(n + 1);
    let mut s = text(r, n, letters);
    let kind = r.below(7);
    let mut line = Vec::new();
    if kind == 6 {
        line.extend_from_slice(&[b'p', b"abc!"[r.below(4)], b"abc!"[r.below(4)]]);
        if !s.is_empty() {
            for _ in 0..r.below(6) {
                let i = r.below(s.len());
                s[i] = line[1 + r.below(2)];
            }
        }
    } else if kind < 3 {
        line.push(b'1' + kind as u8);
        let rare = r.below(3) > 0;
        for _ in 0..=kind {
            line.push(if rare { b'!' + r.below(4) as u8 } else { b"abcde"[r.below(5)] });
        }
        if rare && !s.is_empty() {
            for _ in 0..r.below(4) {
                let i = r.below(s.len());
                s[i] = b'!' + r.below(4) as u8;
            }
        }
    } else {
        let mut p: Vec<u8> = if r.below(3) == 0 || s.is_empty() {
            let m = r.below(12);
            text(r, m, letters)
        } else {
            let a = r.below(s.len());
            let most = (s.len() - a).min([4, 20, 90][r.below(3)]);
            s[a..a + r.below(most + 1)].to_vec()
        };
        p.retain(|b| *b != b' ');
        if !p.is_empty() && r.below(3) == 0 {
            let i = r.below(p.len());
            p[i] = b"abcX"[r.below(4)];
        }
        line.push(b't');
        line.extend_from_slice(&p);
    }
    line.push(b' ');
    line.extend_from_slice(&s);
    line
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let mut out = Vec::new();
    match args.get(1).map(|a| a.as_str()) {
        Some("many") => {
            let mut r = Rng(0x9e37_79b9_7f4a_7c15);
            for _ in 0..args[2].parse::<usize>().unwrap() {
                out.extend_from_slice(&case(&mut r));
                out.push(b'\n');
            }
        }
        Some("cases") => {
            let mut r = Rng(0x2545_f491_4f6c_dd1d);
            for _ in 0..60 {
                let (mut lines, mut said) = (Vec::new(), Vec::new());
                for _ in 0..5 {
                    let l = case(&mut r);
                    lines.extend_from_slice(&l);
                    lines.extend_from_slice(b"\\n");
                    let mut a = Vec::new();
                    answer(&l, &mut a);
                    a.pop();
                    said.extend_from_slice(&a);
                    said.extend_from_slice(b"\\n");
                }
                out.extend_from_slice(b"|");
                out.extend_from_slice(&lines);
                out.extend_from_slice(b"|");
                out.extend_from_slice(&said);
                out.push(b'\n');
            }
        }
        _ => {
            let mut s = Vec::new();
            std::io::stdin().read_to_end(&mut s).unwrap();
            for line in s.split(|b| *b == b'\n').filter(|l| !l.is_empty()) {
                answer(line, &mut out);
            }
        }
    }
    std::io::stdout().write_all(&out).unwrap();
}
