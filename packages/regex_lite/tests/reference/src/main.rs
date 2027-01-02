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
/// Letters of one to four bytes, next to each other and far apart, and classes that part them.
const SCRIPTS: &[&str] = &["a", "b", "1", " ", "é", "ê", "ë", "가", "각", "한", "힣", "글", "中", "😀", "😁", "\u{7f}", "\u{80}", "\u{7ff}", "\u{800}", "\u{ffff}", "\u{10000}", "\u{10ffff}"];
const SORTS: &[&str] = &["[가-힣]", "[^가-힣]", "[é-ê]", "[^é]", "[가각]", "[a-é]", "[각-中]", "[中-힣]", ".", "\\w", "\\W", "[😀-😁]", "[^a😀]", "[\\x{80}-\\x{7ff}]", "[\\x{800}-\\x{10ffff}]", "[ab가]"];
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

fn groups(pattern: &str, text: &str, by: &str) {
    let (mut want, mut swapped) = (String::new(), String::new());
    match Regex::new(pattern) {
        Ok(re) => {
            for m in re.captures_iter(text) {
                let all: Vec<String> = m.iter().map(|g| g.map_or("_".to_string(), |g| format!("{}-{}", g.start(), g.end()))).collect();
                writeln!(want, "{}", all.join(" ")).unwrap();
            }
            swapped = re.replace_all(text, by).to_string() + "\n" + &re.replacen(text, 2, by);
        }
        Err(e) => {
            write!(want, "error: {e}").unwrap();
            swapped += &want;
        }
    }
    let (p, t) = (escaped(pattern.as_bytes()), escaped(text.as_bytes()));
    println!("groups|{p}\\x01{t}|{}", escaped(want.as_bytes()));
    println!("replace|{p}\\x01{t}\\x01{}|{}", escaped(by.as_bytes()), escaped(swapped.as_bytes()));
}

/// A pattern of letters and classes of many scripts that looks at no place, often with a text before it.
fn lettered(r: &mut Lcg, depth: usize) -> String {
    let mut o = String::new();
    if depth == 0 && r.below(3) == 0 {
        for _ in 0..1 + r.below(3) {
            o += r.pick(SCRIPTS);
        }
    }
    for _ in 0..1 + r.below(3) {
        match r.below(if depth > 2 { 4 } else { 6 }) {
            0 | 1 => o += r.pick(SCRIPTS),
            2 | 3 => o += r.pick(SORTS),
            4 => o += &format!("({}|{})", lettered(r, depth + 1), lettered(r, depth + 1)),
            _ => o += &format!("({})", lettered(r, depth + 1)),
        }
        if r.below(2) == 0 {
            o += r.pick(&["*", "+", "?", "*?", "+?", "{2}", "{1,2}"]);
        }
    }
    o
}

/// A pattern with groups, some of them named.
fn grouped(r: &mut Lcg, depth: usize, names: &mut Vec<&str>) -> String {
    let inner = |r: &mut Lcg, names: &mut Vec<&str>| grouped(r, depth + 1, names);
    match r.below(if depth > 4 { 3 } else { 10 }) {
        0 | 1 => r.pick(&["a", "b", "ab", "[ab]", "c?", ".", "\\b"]).to_string(),
        2 => r.pick(&["", "a", "b", "^", "$", "é"]).to_string(),
        3 | 4 => format!("({}|{})", inner(r, names), inner(r, names)),
        5 | 6 => inner(r, names) + &inner(r, names),
        7 if !names.is_empty() => format!("(?<{}>{})", names.pop().unwrap(), inner(r, names)),
        _ => format!("({}){}", inner(r, names), r.pick(TIMES)),
    }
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
    for by in ["$0", "$1", "$2", "$3", "$+1", "${+1}", "${1}", "${1", "$", "$$", "$$1", "$1a", "${1}a", "$x", "${x}y", "$xy", "${}", "$é", "$01",
        "${99999999999999999999}", "$1$2$1", "<$y>", "", "-", "$_", "${ x}", "$-"] {
        groups("(?<x>a+)(b)?", "aab ab a b", by);
    }
    for p in ["(a){0}(b)", "(?<x>a){0}(b)", "((a){0}b)", "((a)|b)*", "(a*)*", "(a*)+", "(?:(a)|(b)|(c))+", "(?i:(A))(b)", "(^a)", "(^(a)|^b)c", "((^))",
        "(a)(?:b)((c))", "(?x) ( a ) b", "(a|ab)(c|bcd)(d*)", "(a??)(a*)", "(a+?)(a*)", "(é)(.)", "(a(b(c)))", "((a)(b)?)+"] {
        groups(p, "abcd aac bé", "[$1|$2|$3|$x]");
    }
    for _ in 0..400 {
        let mut names = vec!["x", "y1", "_z"];
        let p = grouped(&mut r, 0, &mut names);
        let text: String = (0..r.below(10)).map(|_| r.pick(&["a", "a", "b", "b", "c", " ", "é"])).collect();
        let by = r.pick(&["$1", "[$1|$2]", "${1}a$2b", "$x-$y1", "${x}$$${_z}", "-", "<$0>", "$9$x$3"]);
        groups(&p, &text, by);
    }
    for c in (9..14u8).chain(28..128) {
        let c = c as char;
        groups(if c.is_ascii_alphanumeric() || c == '_' { "(?<x>a)(b)?" } else { "(?<x>a)b?" }, "ab", &format!("$1{c}|$x{c}|${{{c}}}|${c}1|${{1{c}}}|{c}$1"));
        if c.is_ascii_alphabetic() || c == '_' {
            groups(&format!("(?<{c}>a)(?<x{c}>b)"), "ab", &format!("${c}|$x{c}|${{{c}}}|${c}1"));
        }
    }
    for by in ["$9", "$10", "$11a", "${11}a", "$12", "$13", "$011", "${18446744073709551615}", "${18446744073709551617}", "${18446744073709551626}"] {
        groups("(a)(b)(c)(d)(e)(f)(g)(h)(i)(j)(k)(l)", "abcdefghijkl", by);
    }
    for by in ["$15", "$16", "$17"] {
        groups("(a)(b)(c)(d)(e)(f)(g)(h)(i)(j)(k)(l)(m)(n)(o)(p)", "abcdefghijklmnop", by);
    }
    for _ in 0..500 {
        let p = lettered(&mut r, 0);
        let few: Vec<&str> = (0..2 + r.below(5)).map(|_| r.pick(SCRIPTS)).collect();
        let text: String = (0..r.below(30)).map(|_| if r.below(8) == 0 { r.pick(SCRIPTS) } else { r.pick(&few) }).collect();
        groups(&p, &text, "<$1|$2>");
    }
}
