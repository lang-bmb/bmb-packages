//! Answers bodies of forms with the origin; `many N` writes N of them.
//! A record is a line with the media type, and then the body up to a byte 30.
use futures_util::{future::ready, stream::once, FutureExt};
use std::io::{Read, Write};
fn put(o: &mut Vec<u8>, t: &[u8]) { for &b in t { match b { 13 => o.extend(b"^M"), 10 => o.extend(b"^J"), _ => o.push(b) } } }
fn told(o: &mut Vec<u8>, t: Option<&[u8]>) { match t { None => o.push(b'-'), Some(t) => { o.push(b'['); put(o, t); o.push(b']'); } } }
fn answer(r: &[u8]) -> Vec<u8> {
    let mut o = vec![];
    let e = r.iter().position(|b| *b == 10).unwrap_or(r.len());
    let body = &r[(e + 1).min(r.len())..];
    let Ok(b) = multer::parse_boundary(String::from_utf8_lossy(&r[..e])) else { return b"no boundary\n".to_vec() };
    told(&mut o, Some(b.as_bytes()));
    let mut m = multer::Multipart::new(once(ready(Ok::<_, std::io::Error>(bytes::Bytes::copy_from_slice(body)))), b);
    loop {
        match m.next_field().now_or_never() {
            Some(Ok(Some(f))) => {
                o.push(b' ');
                told(&mut o, f.name().map(|n| n.as_bytes()));
                told(&mut o, f.file_name().map(|n| n.as_bytes()));
                told(&mut o, f.content_type().map(|k| k.as_ref().as_bytes()));
                match f.bytes().now_or_never() { Some(Ok(d)) => told(&mut o, Some(&d)), _ => { o.push(b'?'); break } }
            }
            Some(Ok(None)) => { o.push(b'.'); break }
            _ => { o.push(b'?'); break }
        }
    }
    o.push(10);
    o
}
/// The parts of a form as this package writes them: those that have a name and that can be written.
fn anew(r: &[u8]) -> Vec<u8> {
    let e = r.iter().position(|b| *b == 10).unwrap_or(r.len());
    let Ok(b) = multer::parse_boundary(String::from_utf8_lossy(&r[..e])) else { return vec![] };
    let mut o = r[..e].to_vec();
    if let Ok(k) = String::from_utf8_lossy(&r[..e]).parse::<mime::Mime>() { o = k.as_ref().as_bytes().to_vec(); }
    o.push(10);
    let printed = |t: &str| t.bytes().all(|b| b == 9 || b >= 32 && b != 127);
    let mut m = multer::Multipart::new(once(ready(Ok::<_, std::io::Error>(bytes::Bytes::copy_from_slice(&r[(e + 1).min(r.len())..])))), b.clone());
    while let Some(Ok(Some(f))) = m.next_field().now_or_never() {
        let (n, w, k) = (f.name().map(String::from), f.file_name().map(String::from), f.content_type().map(|k| k.to_string()));
        let Some(Ok(d)) = f.bytes().now_or_never() else { break };
        let Some(n) = n else { continue };
        if b.is_empty() || !printed(&b) || b.ends_with(' ') || !printed(&n) || n.ends_with('\\') || w.as_ref().map_or(false, |w| !printed(w) || w.ends_with('\\')) { continue }
        o.extend(format!("--{b}\r\nContent-Disposition: form-data; name=\"{}\"", n.replace('"', "\\\"")).bytes());
        if let Some(w) = w { o.extend(format!("; filename=\"{}\"", w.replace('"', "\\\"")).bytes()); }
        o.extend(b"\r\n");
        if let Some(k) = k { o.extend(format!("Content-Type: {k}\r\n").bytes()); }
        o.extend(b"\r\n"); o.extend(&d[..]); o.extend(b"\r\n");
    }
    o.extend(format!("--{b}--\r\n").bytes());
    // The origin reads it back.
    assert!(answer(&o).ends_with(b".\n"));
    o.push(30);
    o
}
struct Dice(u64);
impl Dice {
    fn to(&mut self, n: usize) -> usize { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; (self.0 % n as u64) as usize }
    fn of<'a>(&mut self, a: &[&'a str]) -> &'a str { a[self.to(a.len())] }
}
const VALUES: [&str; 18] = ["a", "\"a\"", "\"\"", "", "\"a b\"", "\"a;b\"", "\"a\\\"b\"", "\"C:\\dir\\f.txt\"", "a b", "a;", "\"\u{e9}t\u{e9}\"", "\u{e9}", "\"a=b\"", "x\"y", "\"%22\"", "\"q\"  ", "\"\\\"\"", "\"x\"y"];
const KINDS: [&str; 7] = ["text/plain", "TEXT/plain; charset=UTF-8", "image/png", "application/octet-stream", "a", "", "text/plain; charset=\"utf-8\""];
fn body(d: &mut Dice, b: &str) -> String {
    let mut s = String::from(d.of(&["", "", "", "\r\n", "before\r\n", "--", "\r"]));
    for _ in 0..d.to(4) {
        s += "--"; s += b; s += d.of(&["", "", "", "", "", "", " ", "\t ", "-"]); s += d.of(&["\r\n", "\r\n", "\r\n", "\r\n", "\r\n", "\r\n", "\r\n", "\n", "\r"]);
        for _ in 0..[1, 1, 1, 2][d.to(4)] {
            s += d.of(&["Content-Disposition", "content-disposition", "CONTENT-DISPOSITION", "Content-Dispositio"]); s += d.of(&[": ", ":", ":  "]); s += d.of(&["form-data", "form-data", "attachment"]);
            for _ in 0..d.to(4) { s += d.of(&["; ", ";", " ; "]); s += d.of(&["name", "name", "filename", "filename", "x"]); s += d.of(&["=", "=", " = "]); s += d.of(&VALUES); }
            s += "\r\n";
        }
        if d.to(2) == 0 { s += d.of(&["Content-Type", "content-type"]); s += ": "; s += d.of(&KINDS); s += "\r\n"; }
        if d.to(9) == 0 { s += "x-other: 1\r\n"; }
        s += "\r\n";
        for _ in 0..d.to(5) { s += d.of(&["data", "\r\n", "\r", "\r\n--", "--", "more data than sixteen bytes", "\n", "\r\n--B", "0", "\u{e9}"]); }
        s += "\r\n";
    }
    s += "--"; s += b; s += d.of(&["--", "--", "--", "--\r\n", "--after", ""]);
    if d.to(5) == 0 { let mut n = d.to(s.len() + 1); while !s.is_char_boundary(n) { n -= 1 } s.truncate(n); }
    s
}
fn record(d: &mut Dice) -> Vec<u8> {
    let b = d.of(&["B", "B-1", "----WebKitFormBoundary7MA4YWxkTrZu0gW", "B", "\"B 1\""]);
    let mut r = format!("{}; {}={}\n", d.of(&["multipart/form-data"; 12][..11].iter().copied().chain(["multipart/mixed"]).collect::<Vec<_>>()), d.of(&["boundary", "boundary", "boundary", "boundary", "Boundary", "bound"]), b);
    r += &body(d, b.trim_matches('"'));
    let mut r = r.into_bytes();
    if d.to(6) == 0 { let p = d.to(r.len()); if r[p].is_ascii_alphanumeric() { r[p] = b"bdxB09-"[d.to(7)]; } }
    // What the origin reads otherwise, as ORIGIN.md says: a part with no header line, and header lines after which a bare LF ends the empty one.
    let has = |t: &[u8]| r.windows(t.len()).any(|w| w == t);
    if has(b"\n\n") || has(format!("{}\r\n\r\n", b.trim_matches('"')).as_bytes()) || r.windows(4).any(|w| w[1..] == *b"\n\r\n" && w[0] != 13) { return record(d); }
    r
}
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let mut w = std::io::BufWriter::new(std::io::stdout());
    if a.len() == 3 { let mut d = Dice(88172645463325252); for _ in 0..a[2].parse().unwrap() { w.write_all(&record(&mut d)).unwrap(); w.write_all(&[30]).unwrap(); } return; }
    if a.len() == 2 && a[1] == "cases" {
        println!("# Written by tests/reference with the origin, multer 3.1.0; the forms written anew (w) are read with it too.");
        let esc = |t: &[u8]| t.iter().map(|&b| match b { b'\n' => "\\n".into(), b'\\' => "\\\\".into(), 32..=126 if b != b'|' => (b as char).to_string(), _ => format!("\\x{b:02x}") }).collect::<String>();
        let mut d = Dice(362436069);
        for k in 0..60 {
            let rs: Vec<Vec<u8>> = (0..10).map(|_| record(&mut d)).collect();
            let i: Vec<u8> = rs.iter().flat_map(|r| [&r[..], &[30]].concat()).collect();
            let o: Vec<u8> = rs.iter().flat_map(|r| if k % 2 == 0 { answer(r) } else { anew(r) }).collect();
            println!("{}|{}|{}", if k % 2 == 0 { "r" } else { "w" }, esc(&i), esc(&o));
        }
        return;
    }
    let again = a.len() == 2 && a[1] == "w";
    let mut s = vec![]; std::io::stdin().read_to_end(&mut s).unwrap();
    for r in s.split(|b| *b == 30) { if !r.is_empty() { w.write_all(&if again { anew(r) } else { answer(r) }).unwrap(); } }
}
