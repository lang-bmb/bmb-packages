//! Writes `reference.txt`: lines of text and what the origin says of each, in gotgan's format
//! `ARGS|STDIN|STDOUT`. With an argument it answers the lines of its input.
use std::io::Read;
use uuid::{Builder, Uuid, Variant};

fn answer(l: &str) -> String {
    let Ok(u) = Uuid::parse_str(l) else { return "-".into() };
    let v = match u.get_variant() {
        Variant::NCS => "ncs",
        Variant::RFC4122 => "rfc4122",
        Variant::Microsoft => "microsoft",
        _ => "future",
    };
    let (s, h, b, n) = (u.simple(), u.hyphenated(), u.braced(), u.urn());
    let four = Builder::from_random_bytes(*u.as_bytes()).into_uuid();
    format!("{} {v} {s:x} {s:X} {h:x} {h:X} {b:x} {b:X} {n:x} {n:X} {four}", u.get_version_num())
}

struct Dice(u64);
impl Dice {
    fn to(&mut self, n: u64) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % n) as usize
    }
}

fn lines() -> Vec<String> {
    // The texts of the origin's own tests of its parser, taken and refused, and some beside them.
    let mut v: Vec<String> = ["", "!", "F9168C5E-CEB2-4faa-B6BF-329BF39FA1E45", "F9168C5E-CEB2-4faa-BBF-329BF39FA1E4", "F9168C5E-CEB2-4faa-BGBF-329BF39FA1E4", "F9168C5E-CEB2-4faa-B6BFF329BF39FA1E4", "F9168C5E-CEB2-4faa", "F9168C5E-CEB2-4faaXB6BFF329BF39FA1E4", "F9168C5E-CEB-24fa-eB6BFF32-BF39FA1E4", "01020304-1112-2122-3132-41424344", "67e5504410b1426f9247bb680e5fe0c8", "67e55044-10b1-426f-9247-bb680e5fe0c8", "F9168C5E-CEB2-4faa-B6BF-329BF39FA1E4", "67e5504410b1426f9247bb680e5fe0cg", "67e5504410b1426%9247bb680e5fe0c8", "{67e55044-10b1-426f-9247-bb680e5fe0c8}", "{67e55044-10b1-426f-9247-bb680e5fe0c8)", "(67e55044-10b1-426f-9247-bb680e5fe0c8}", "{67e5504410b1426f9247bb680e5fe0c8}", "urn:uuid:67e55044-10b1-426f-9247-bb680e5fe0c8", "URN:UUID:67E55044-10B1-426F-9247-BB680E5FE0C8", "Urn:uUid:67e55044-10b1-426f-9247-bb680e5fe0c8", "urn-uuid:67e55044-10b1-426f-9247-bb680e5fe0c8", "urn:uuid:67e5504410b1426f9247bb680e5fe0c8", "00000000-0000-0000-0000-000000000000", "ffffffff-ffff-ffff-ffff-ffffffffffff", "550e8400-e29b-41d4-a716-446655440000 "].map(String::from).into();
    let mut d = Dice(2463534242);
    let some = b"09afAFgG@`/:-{}uU ";
    for i in 0..600 {
        let mut b = [0; 16];
        b.iter_mut().for_each(|x| *x = d.to(256) as u8);
        let u = Uuid::from_bytes(b);
        let t = match d.to(8) {
            0 => format!("{:x}", u.simple()),
            1 => format!("{:X}", u.simple()),
            2 => format!("{:x}", u.hyphenated()),
            3 => format!("{:X}", u.hyphenated()),
            4 => format!("{:x}", u.braced()),
            5 => format!("{:X}", u.braced()),
            6 => format!("{:x}", u.urn()),
            _ => format!("{:X}", u.urn()),
        };
        let mut t = t.into_bytes();
        if i % 2 == 1 {
            let k = d.to(t.len() as u64);
            t[k] = some[d.to(some.len() as u64)];
        }
        if i % 16 == 3 {
            t.remove(d.to(36).min(t.len() - 1));
        }
        v.push(String::from_utf8(t).unwrap());
    }
    // Every byte that can stand in a line, where a digit does.
    v.extend((32..127).map(|c: u8| format!("67e55044-10b1-426f-9247-bb680e5fe0c{}", c as char)));
    v
}

fn main() {
    if std::env::args().len() > 1 {
        let mut s = String::new();
        std::io::stdin().read_to_string(&mut s).unwrap();
        s.lines().for_each(|l| println!("{}", answer(l)));
        return;
    }
    for part in lines().chunks(10) {
        let (mut a, mut b) = (String::new(), String::new());
        for l in part {
            a += &(l.replace('\\', "\\\\").replace('|', "\\x7c") + "\\n");
            b += &(answer(l) + "\\n");
        }
        println!("|{a}|{b}");
    }
}
