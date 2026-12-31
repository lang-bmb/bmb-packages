//! Writes `reference.txt`: lines and what the origin makes of each, in gotgan's format
//! `ARGS|STDIN|STDOUT`. The bytes of the lines are hexadecimal digits: with `r` a text to read,
//! with `w` names and values to write. With an argument it answers the lines of its input; with
//! `many MODE N` it writes N lines to answer.
use form_urlencoded::{parse, Serializer};
use std::io::Read;

fn hex(b: &[u8]) -> String {
    b.iter().map(|c| format!("{c:02x}")).collect()
}

fn bytes(s: &str) -> Vec<u8> {
    (0..s.len() / 2).map(|i| u8::from_str_radix(&s[2 * i..2 * i + 2], 16).unwrap()).collect()
}

fn answer(mode: &str, l: &str) -> String {
    if mode == "r" {
        return parse(&bytes(l)).map(|(n, v)| format!("{}:{},", hex(n.as_bytes()), hex(v.as_bytes()))).collect();
    }
    let mut s = Serializer::new(String::new());
    for f in l.split_terminator(',') {
        let text = |x| String::from_utf8(bytes(x)).unwrap();
        match f.split_once(':') {
            Some((n, v)) => s.append_pair(&text(n), &text(v)),
            None => s.append_key_only(&text(f)),
        };
    }
    s.finish()
}

struct Dice(u64);
impl Dice {
    fn to(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % n as u64) as usize
    }
    fn of<'a>(&mut self, a: &[&'a str]) -> &'a str {
        a[self.to(a.len())]
    }
}

const PARTS: [&str; 34] = [
    "&", "&", "=", "=", "+", "%", "%2", "%2B", "%2b", "%zz", "%26", "%3D", "%25", "%00", "%F0%9F%98%80", "%EA%B0%80",
    "%E2%82", "%ff", "%C3", "%A9", "a", "name", "value", "Z9", " ", "*-._", "~", "/?", "é", "가", "%g1", "%1g", "&&", "==",
];
const WORDS: [&str; 16] =
    ["", "a", "name", " ", "a b", "&", "=", "%", "+", "é", "가나", "😀", "*-._~", "%41", "0\n\t\0", "a&b=c+d"];

fn line(d: &mut Dice, mode: &str) -> String {
    let n = d.to(8);
    if mode == "r" {
        let mut t: Vec<u8> = (0..n + d.to(6)).flat_map(|_| d.of(&PARTS).bytes()).collect();
        if !t.is_empty() && d.to(3) == 0 {
            let i = d.to(t.len());
            t[i] = d.to(256) as u8;
        }
        return hex(&t);
    }
    let mut l = String::new();
    for _ in 0..n {
        let w: String = (0..1 + d.to(3)).map(|_| d.of(&WORDS)).collect();
        l += &hex(w.as_bytes());
        if d.to(6) > 0 {
            l += ":";
            l += &hex(d.of(&WORDS).as_bytes());
        }
        l += ",";
    }
    l
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    if a.len() == 4 {
        let mut d = Dice(88172645463325252);
        for _ in 0..a[3].parse::<u64>().unwrap() {
            println!("{}", line(&mut d, &a[2]));
        }
        return;
    }
    if a.len() == 2 {
        let mut s = String::new();
        std::io::stdin().read_to_string(&mut s).unwrap();
        let out: String = s.lines().map(|l| answer(&a[1], l) + "\n").collect();
        print!("{out}");
        return;
    }
    println!("# Written by tests/reference with the origin, form_urlencoded 1.2.2.");
    let show = |mode: &str, ls: Vec<String>| {
        for c in ls.chunks(50) {
            let (mut i, mut o) = (String::new(), String::new());
            for l in c {
                i += &format!("{l}\\n");
                o += &(answer(mode, l) + "\n").replace('\n', "\\n");
            }
            println!("{mode}|{i}|{o}");
        }
    };
    // Every byte alone, as a value, and escaped.
    let mut r: Vec<String> = (0..=255u8).flat_map(|b| [hex(&[b]), hex(&[b'a', b'=', b]), hex(format!("x=%{b:02x}&%{b:02X}").as_bytes())]).collect();
    let mut d = Dice(2463534242);
    r.extend((0..3000).map(|_| line(&mut d, "r")));
    show("r", r);
    let mut w: Vec<String> = (0..128u8).map(|b| format!("{b:02x}:{b:02x},")).collect();
    w.extend((0..2000).map(|_| line(&mut d, "w")));
    show("w", w);
}
