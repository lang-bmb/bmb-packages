//! Reads and writes chunked bodies with the origin. Each line of the input is `D n text`, a text that comes in pieces
//! of n bytes, or `E n data`, data to be written in chunks of n bytes; texts and data in hexadecimal digits.
//! `many N` writes N lines, `cases` the cases of the package.
use std::io::{Error, ErrorKind, Read, Write};
struct Dice(u64);
impl Dice {
    fn to(&mut self, n: usize) -> usize { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; (self.0 % n as u64) as usize }
    fn of<'a>(&mut self, a: &[&'a str]) -> &'a str { a[self.to(a.len())] }
}
/// Gives at most n bytes at a time, and says at the end that more may come.
struct Pieces<'a>(&'a [u8], usize, usize);
impl Read for Pieces<'_> {
    fn read(&mut self, b: &mut [u8]) -> std::io::Result<usize> {
        let k = b.len().min(self.1).min(self.0.len() - self.2);
        if k == 0 && !b.is_empty() { return Err(Error::from(ErrorKind::WouldBlock)); }
        b[..k].copy_from_slice(&self.0[self.2..self.2 + k]); self.2 += k; Ok(k)
    }
}
fn hex(t: &[u8]) -> String { t.iter().map(|b| format!("{b:02x}")).collect() }
fn bytes(t: &str) -> Vec<u8> { (0..t.len() / 2).map(|i| u8::from_str_radix(&t[2 * i..2 * i + 2], 16).unwrap()).collect() }
fn line(d: &mut Dice) -> String {
    let n = 1 + d.to(9);
    if d.to(4) == 0 { let k = d.to(60); let v: Vec<u8> = (0..k).map(|_| d.to(256) as u8).collect(); return format!("E {} {}", d.to(20), hex(&v)); }
    let mut t = vec![];
    for _ in 0..d.to(4) {
        let k = 1 + d.to(20);
        let s = match d.to(6) { 0 => format!("{k:X}"), 1 => format!("000{k:x}"), 2 => d.of(&["", "g", "0x5", "10000000000000005", "fffffffffffffffff", "+5", " 5", "5 5", "00000000000000000000005"]).into(), _ => format!("{k:x}") };
        t.extend(s.bytes());
        t.extend(match d.to(5) { 0 => d.of(&[" ", "\t ", ";a=b", " ;x", ";\u{e9}", ";\u{1}", ";\n", "; \"\t\"", ";\u{7f}", "\n"]), _ => "" }.bytes());
        t.extend(d.of(&["\r\n", "\r\n", "\r\n", "\r\n", "\r\n", "\r\n", "\r\n", "\n", "\r"]).bytes());
        t.extend((0..k).map(|_| d.to(256) as u8));
        t.extend(d.of(&["\r\n", "\r\n", "\r\n", "\r\n", "\r\n", "\r\n", "\r\n", "\n", "\r", "x\r\n"]).bytes());
    }
    t.extend(d.of(&["0\r\n\r\n", "0\r\n\r\n", "00;x\r\n\r\nmore", "0\r\n\r\nGET", "0\r\nA: b\r\n\r\n", "0\r\n", ""]).bytes());
    if d.to(6) == 0 { let k = d.to(t.len() + 1); t.truncate(k); }
    format!("D {n} {}", hex(&t))
}
fn play(l: &str) -> String {
    let f: Vec<&str> = l.split(' ').collect(); let n: usize = f[1].parse().unwrap(); let t = bytes(f[2]);
    if f[0] == "E" { let mut out = vec![]; chunked_transfer::Encoder::with_chunks_size(&mut out, n).write_all(&t).unwrap(); return hex(&out); }
    let mut d = chunked_transfer::Decoder::new(Pieces(&t, n, 0)); let mut out = vec![]; let mut b = [0; 7];
    let end = loop { match d.read(&mut b) { Ok(0) => break "whole", Ok(k) => out.extend(&b[..k]), Err(e) if e.kind() == ErrorKind::WouldBlock => break "more", Err(_) => break "none" } };
    format!("{end} {} {}", d.get_ref().2, hex(&out))
}
fn main() {
    let a: Vec<String> = std::env::args().collect();
    if a.len() == 3 { let mut d = Dice(88172645463325252); for _ in 0..a[2].parse::<u64>().unwrap() { println!("{}", line(&mut d)); } return; }
    if a.len() == 2 {
        println!("# Written by tests/reference with the origin, chunked_transfer 1.6.0.");
        let mut d = Dice(362436069);
        for _ in 0..100 { let ls: Vec<String> = (0..20).map(|_| line(&mut d)).collect(); println!("r|{}\\n|{}\\n", ls.join("\\n"), ls.iter().map(|l| play(l)).collect::<Vec<_>>().join("\\n")); }
        return;
    }
    let mut s = String::new(); std::io::stdin().read_to_string(&mut s).unwrap();
    let mut o = String::new(); for l in s.lines() { o += &play(l); o.push('\n'); } print!("{o}");
}
