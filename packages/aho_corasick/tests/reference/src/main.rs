//! Writes what the origin answers to the lines that `driver.bmb` reads.
use aho_corasick::{AhoCorasick, AhoCorasickBuilder, MatchKind};
use std::io::{Read, Write};

fn answer(line: &[u8], out: &mut Vec<u8>) {
    let b = match line.iter().position(|c| *c == b':') {
        None | Some(0) => return,
        Some(b) => b,
    };
    let mut texts: Vec<&[u8]> = line[1..b].split(|c| *c == b',').collect();
    texts.remove(0);
    let kind = match line[0] {
        b's' => MatchKind::Standard,
        b'f' => MatchKind::LeftmostFirst,
        _ => MatchKind::LeftmostLongest,
    };
    let ac: AhoCorasick = AhoCorasickBuilder::new().match_kind(kind).build(&texts).unwrap();
    let s = &line[b + 1..];
    for m in ac.find_iter(s) {
        write!(out, "{} {} {};", m.pattern().as_usize(), m.start(), m.end()).unwrap();
    }
    out.push(b'=');
    let with: Vec<String> = (0..texts.len()).map(|i| format!("<{i}>")).collect();
    out.extend_from_slice(&ac.replace_all_bytes(s, &with));
    out.push(b'\n');
}

fn main() {
    let (mut s, mut out) = (Vec::new(), Vec::new());
    std::io::stdin().read_to_end(&mut s).unwrap();
    for line in s.split(|b| *b == b'\n').filter(|l| !l.is_empty()) {
        answer(line, &mut out);
    }
    std::io::stdout().write_all(&out).unwrap();
}
