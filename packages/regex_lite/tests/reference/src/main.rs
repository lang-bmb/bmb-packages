//! Writes `tests/reference.txt`: what the origin crate `regex-lite` 0.1.9 answers to
//! patterns and texts put together at random, to one pattern for each of its errors, to every
//! ASCII character at each place where a pattern gives characters a meaning, and to every class.
//!
//!     cargo run --release --manifest-path tests/reference/Cargo.toml > tests/reference.txt
use regex_lite::Regex;
use std::fmt::Write;

struct Lcg(u64);

impl Lcg {
    fn below(&mut self, n: usize) -> usize {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        ((self.0 >> 33) % n as u64) as usize
    }
    fn pick<'a>(&mut self, xs: &[&'a str]) -> &'a str {
        xs[self.below(xs.len())]
    }
}

const ITEMS: &[&str] = &[
    "a", "b", "c", "A", "_", "1", " ", "é", "한", "-", ".", "^", "$", "\\b", "\\B", "\\<", "\\>", "\\A", "\\z",
    "\\b{start}", "\\b{end}", "\\b{start-half}", "\\b{end-half}", "\\d", "\\w", "\\s", "\\D", "\\W", "\\S", "\\n",
    "\\x61", "\\u{D55C}", "\\.",
];
const PARTS: &[&str] = &[
    "a", "b", "A-B", "a-c", "[:alpha:]", "[:^digit:]", "\\d", "\\W", "\\n", "é", "가-힣", "_", "1-9", ".", "\\]", "\\x41",
];
const CLASSES: &[&str] = &[
    "alnum", "alpha", "ascii", "blank", "cntrl", "digit", "graph", "lower", "print", "punct", "space", "upper", "word", "xdigit",
];
/// Where a character of the pattern decides what it means.
const PLACES: &[&str] =
    &["a_", "a\\_", "[a\\_]", "[a_]", "(?_)a.", "(?_:a.)", "(?P<_>a)", "(?<b_>a)", "a{_}", "a{1_}", "(?x)a _ a", "(?P_a)", "(?_<a>a)", "\\b{start_"];
/// Blanks that are not ASCII, and their neighbours, for `(?x)`.
const BLANKS: &[u32] = &[
    0x84, 0x85, 0x86, 0x9f, 0xa0, 0xa1, 0x167f, 0x1680, 0x1681, 0x1fff, 0x2000, 0x200a, 0x200b, 0x2027, 0x2028, 0x2029, 0x202a,
    0x202e, 0x202f, 0x2030, 0x205e, 0x205f, 0x2060, 0x2fff, 0x3000, 0x3001,
];
const OPENS: &[&str] = &["(", "(?:", "(?i:", "(?s:", "(?m:", "(?U:", "(?x: ", "(?R:", "(?mR:", "(?i-s:"];
const TIMES: &[&str] =
    &["*", "+", "?", "*?", "+?", "??", "{2}", "{1,2}", "{0,2}?", "{1,}", "{0}", "{0,1}", "{2,}?", "{ 1 , 2 }"];
const LETTERS: &[&str] = &["a", "a", "b", "b", "c", "A", "B", "_", "1", " ", "-", "\n", "\r", "é", "한"];
const WRONG: &[&str] = &[
    "(((", "(", "(?", "(a", ")", "a)", "(?=a)", "(?<!a)", "(?)", "(?P<", "(?P<a", "(?P<1>a)", "(?P<>a)", "(?P<a>a)(?P<a>b)",
    "(?z)", "(?i-i-s)", "(?ii)", "(?i", "(?i-)", "a{}", "a{4294967296}", "\\x{g}", "\\x{41", "\\x{}", "\\x{D800}",
    "\\x4", "\\xzz", "\\uD800", "\\x", "\\", "\\1", "\\pL", "\\q", "*", "a|+", "{2}", "a{", "a{2", "a{2,", "a{2,3",
    "a{2,3x", "a{3,2}", "[a", "[a-\\d]", "[\\b]", "[a-", "[^", "[]", "[z-a]", "[", "[[a]]", "[a&&b]", "[a--b]", "[a~~b]",
    "\\b{star", "\\b{middle}", "\\b{", "[[:foo:]]", "a{2}{", "(?x) a # b\n{",
];

fn class(r: &mut Lcg) -> String {
    let mut o = String::from("[");
    o += r.pick(&["", "", "^"]);
    o += r.pick(&["", "", "-", "]"]);
    for _ in 0..1 + r.below(3) {
        o += r.pick(PARTS);
    }
    o + "]"
}

fn item(r: &mut Lcg, depth: usize) -> String {
    let mut o = match r.below(10) {
        0..=5 => r.pick(ITEMS).to_string(),
        6 => class(r),
        _ if depth > 3 => "a".to_string(),
        _ => r.pick(OPENS).to_string() + &either(r, depth + 1) + ")",
    };
    for _ in 0..2 {
        if r.below(3) == 0 {
            o += r.pick(TIMES);
        }
    }
    o
}

fn either(r: &mut Lcg, depth: usize) -> String {
    let mut o = String::new();
    for k in 0..[1, 1, 1, 2, 3][r.below(5)] {
        if k > 0 {
            o.push('|');
        }
        for _ in 0..r.below(4) {
            o += &item(r, depth);
        }
    }
    o
}

fn escaped(s: &[u8]) -> String {
    let mut o = String::new();
    for &c in s {
        match c {
            b'\\' => o += "\\\\",
            b'\n' => o += "\\n",
            b'|' => o += "\\x7c",
            0x20..=0x7e => o.push(c as char),
            _ => write!(o, "\\x{c:02x}").unwrap(),
        }
    }
    o
}

fn find(pattern: &str, text: &str) {
    let mut want = String::new();
    match Regex::new(pattern) {
        Ok(re) => re.find_iter(text).for_each(|m| writeln!(want, "{}-{}", m.start(), m.end()).unwrap()),
        Err(e) => write!(want, "error: {e}").unwrap(),
    }
    println!("find|{}\\x01{}|{}", escaped(pattern.as_bytes()), escaped(text.as_bytes()), escaped(want.as_bytes()));
}

fn main() {
    println!("# Written by tests/reference: a pattern, \\x01, a text | the places of the matches that regex-lite 0.1.9 gives");
    for p in WRONG {
        find(p, "a");
    }
    find(&format!("{}a{}", "(".repeat(51), ")".repeat(51)), "a");
    find(&format!("{}a{}", "(".repeat(49), ")".repeat(49)), "a");
    find(&format!("{}a{}", "(".repeat(50), ")".repeat(50)), "a");
    for p in PLACES {
        for c in (9..14u8).chain(28..128) {
            let c = (c as char).to_string();
            find(&p.replace('_', &c), &format!("aA a{c}a aa{c}{c}\n1"));
        }
    }
    for &c in BLANKS {
        let c = char::from_u32(c).unwrap();
        find(&format!("(?x)a{c}a"), &format!("aa a{c}a"));
    }
    let ascii: String = (0..128u8).map(|c| c as char).collect();
    for c in CLASSES {
        for p in [format!("[[:{c}:]]+"), format!("[[:^{c}:]]+"), format!("(?i)[[:{c}:]]+"), format!("[[:{c}]]")] {
            find(&p, &ascii);
        }
    }
    for p in ["\\d+", "\\D+", "\\s+", "\\S+", "\\w+", "\\W+", ".+", "(?s).+", "(?R).+", "\\b", "\\B"] {
        find(p, &ascii);
    }
    let mut r = Lcg(118);
    for _ in 0..600 {
        let p = r.pick(&["", "", "", "", "(?i)", "(?m)", "(?x)", "(?s)", "(?U)", "(?mR)"]).to_string() + &either(&mut r, 0);
        let text: String = (0..r.below(12)).map(|_| r.pick(LETTERS)).collect();
        find(&p, &text);
    }
    for t in ["", "a.b", "\\.+*?()|[]{}^$#&-~", "한 글 é", "0aZ_<>\n"] {
        println!("escape|\\x01{}|{}", escaped(t.as_bytes()), escaped(regex_lite::escape(t).as_bytes()));
    }
}
