//! Answers lines of media types with the origin; `many N` writes N lines.
use mime::{Mime, MimeIter};
use std::io::Read;
type Parts = (String, String, Option<String>, String, Vec<(String, String)>);
fn parts(m: &Mime) -> Parts {
    let mut ps: Vec<(String, String)> = m.params().map(|(n, v)| (n.to_string(), v.to_string())).collect();
    // Of `a/b; charset="utf-8"; c=d` the origin gives `"utf-` as the charset: it forgets the quote when a parameter follows.
    if ps.len() > 1 && ps[0].1 == "\"utf-" && m.as_ref()[m.essence_str().len()..].starts_with("; charset=\"utf-8\"") { ps[0].1 = "utf-8".into(); }
    (m.type_().to_string(), m.subtype().to_string(), m.suffix().map(|s| s.to_string()), m.essence_str().to_string(), ps)
}
fn token(s: &str) -> bool { !s.is_empty() && s.bytes().all(|b| b.is_ascii_alphanumeric() || b"!#$%&'*+-.^_`|~".contains(&b)) }
/// What the package writes for these parts: the origin has nothing that builds a media type.
fn anew(m: &Mime) -> String {
    let (_, s, _, essence, ps) = parts(m);
    if s.is_empty() || ps.iter().any(|(_, v)| v.is_empty() || v.contains(['"', '\\'])) { return "-".into(); }
    let t = essence + &ps.iter().map(|(n, v)| if token(v) { format!("; {n}={v}") } else { format!("; {n}=\"{v}\"") }).collect::<String>();
    // The origin reads it back as the same.
    assert_eq!(parts(&t.parse::<Mime>().unwrap()), parts(m));
    t
}
fn fault(l: &str, e: &str) -> String {
    match e.strip_prefix("mime parse error: ").unwrap() {
        "a slash (/) was missing between the type and subtype" => "no slash".into(),
        "an equals sign (=) was missing between a parameter and its value" => "no equal".into(),
        "a quote (\") was missing from a parameter value" => "no quote".into(),
        o => { let at = o.rsplit(' ').next().unwrap(); assert!(at.parse::<usize>().unwrap() < l.len()); format!("at {at}") }
    }
}
fn answer(l: &str, last: &str) -> String {
    let mut o = match l.parse::<Mime>() {
        Err(e) => fault(l, &e.to_string()),
        Ok(m) => {
            let p = parts(&m);
            let mut o = format!("[{}] [{}]", p.0, p.1);
            if let Some(s) = &p.2 { o += &format!(" +[{s}]"); }
            for (n, v) in &p.4 { o += &format!(" [{n}~{v}]"); }
            if let Some((_, c)) = p.4.iter().find(|(n, _)| n == "charset") { o += &format!(" charset {c}"); }
            if p.3 == "text/plain" { o += " plain"; }
            o += &format!(" {}", anew(&m));
            // The origin's `==` never looks at the values of the parameters, so the parts are compared.
            if last.parse::<Mime>().map_or(false, |n| parts(&n) == p) { o += " ="; }
            o
        }
    };
    for r in MimeIter::new(l) { match r { Ok(m) => { o += " / "; o += m.as_ref() } Err(s) => { o += " / !"; o += s } } }
    o
}
struct Dice(u64);
impl Dice {
    fn to(&mut self, n: usize) -> usize { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; (self.0 % n as u64) as usize }
    fn of<'a>(&mut self, a: &[&'a str]) -> &'a str { a[self.to(a.len())] }
}
const TYPES: [&str; 12] = ["text/plain", "TEXT/Plain", "text/html", "image/svg+xml", "*/*", "a/b+c+d", "a/+b", "a/b+", "a/", "a", "/b", "application/vnd.x.Y+JSON"];
const NAMES: [&str; 9] = ["charset", "CharSet", "q", "Boundary", "a b", "", "charsets", "x*", " y"];
const VALUES: [&str; 22] = ["utf-8", "UTF-8", "Latin1", "0.5", "", "\"\"", "\"utf-8\"", "\"UTF-8\"", "\"a b\"", "\"a;b=c, d\"", "\"\"\"", "\"a\\\"b\"", "\"a", "a\"", "\"\u{e9}\"", "\u{e9}", "\"a\tb\"", "\"Q\"", "\"\\\"", "a/b", "x\"y\"", "\"q\"  "];
fn line(d: &mut Dice, last: &str) -> String {
    if d.to(5) == 0 { return if d.to(2) == 0 { last.into() } else { last.to_uppercase() }; }
    let mut l = String::new();
    for _ in 0..[1, 1, 1, 2, 3][d.to(5)] {
        if !l.is_empty() { l += d.of(&[",", ", ", " , ", ",,", ";", " "]); }
        l += d.of(&TYPES);
        for _ in 0..[0, 1, 1, 2, 3][d.to(5)] {
            l += d.of(&[";", "; ", "; ", ";  ", " ;", ";;"]);
            if d.to(9) > 0 { l += d.of(&NAMES); l += d.of(&["=", "=", "=", "=", "=", "=", "", " =", "= ", "=="]); l += d.of(&VALUES); }
        }
    }
    // One byte changed, now and then.
    if d.to(6) == 0 && l.is_ascii() && !l.is_empty() { let p = d.to(l.len()); let b = (1 + d.to(127)) as u8; if b != 10 { unsafe { l.as_bytes_mut()[p] = b; } } }
    l
}
fn lines(d: &mut Dice, n: usize) -> Vec<String> { let mut v: Vec<String> = vec![]; for _ in 0..n { let l = loop {
        let l = line(d, v.last().map_or("", |s| s));
        // The origin's iterator stops the program when it steps into the middle of a character.
        if l.is_ascii() || std::panic::catch_unwind(|| MimeIter::new(&l).count()).is_ok() { break l; }
    }; v.push(l); } v }
fn answers(ls: &[&str]) -> String { ls.iter().enumerate().map(|(i, l)| answer(l, if i > 0 { ls[i - 1] } else { "" }) + "\n").collect() }
fn main() {
    let a: Vec<String> = std::env::args().collect();
    std::panic::set_hook(Box::new(|p| if !p.to_string().contains("char boundary") { eprintln!("{p}") }));
    if a.len() == 3 { for l in lines(&mut Dice(88172645463325252), a[2].parse().unwrap()) { println!("{l}"); } return; }
    if a.len() == 2 {
        // The cases of the package: 100 of 50 lines.
        println!("# Written by tests/reference with the origin, mime 0.3.17; what the package builds anew is checked with it.");
        let esc = |t: &str| t.bytes().map(|b| match b { b'\n' => "\\n".into(), b'\\' => "\\\\".into(), 32..=126 if b != b'|' => (b as char).to_string(), _ => format!("\\x{b:02x}") }).collect::<String>();
        let mut d = Dice(362436069);
        for _ in 0..100 {
            let ls = lines(&mut d, 50);
            println!("r|{}|{}", esc(&(ls.join("\n") + "\n")), esc(&answers(&ls.iter().map(|s| s.as_str()).collect::<Vec<_>>())));
        }
        return;
    }
    let mut s = String::new(); std::io::stdin().read_to_string(&mut s).unwrap();
    print!("{}", answers(&s.split_terminator('\n').collect::<Vec<_>>()));
}
