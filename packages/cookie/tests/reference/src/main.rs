//! Answers lines of Set-Cookie with the origin; `many N` writes N lines.
use cookie::{Cookie, ParseError, SameSite};
use std::io::Read;
fn answer(l: &str) -> String {
    let pieces = l.split(';').filter(|p| !p.trim().is_empty());
    let ps: String = Cookie::split_parse(l).zip(pieces).map(|(r, p)| match r {
        Ok(c) => format!(" / {}~{}", c.name(), c.value()),
        Err(ParseError::MissingPair) => " / no pair".into(),
        Err(ParseError::EmptyName) => " / no name".into(),
        // `split_parse` looks for a disguised prefix before it looks for the `=`, `parse` after it, as the package does.
        Err(_) if !p.contains('=') => " / no pair".into(),
        Err(_) => " / disguised".into(),
    }).collect();
    set_cookie(l) + &ps
}
fn set_cookie(l: &str) -> String {
    match Cookie::parse(l) {
        Err(ParseError::MissingPair) => "no pair".into(),
        Err(ParseError::EmptyName) => "no name".into(),
        Err(_) => "disguised".into(),
        Ok(c) => {
            let p = |o: Option<&str>| o.map_or(" -".into(), |s| format!(" [{s}]"));
            let path = l.split(';').skip(1).filter_map(|a| a.split_once('=')).filter(|(k, _)| k.trim().eq_ignore_ascii_case("path")).last().map(|(_, v)| v.trim());
            assert_eq!(c.path(), path);
            let _ = path;
            // `Cookie::domain` leaves out a dot at the beginning.
            let domain = l.split(';').skip(1).filter_map(|a| a.split_once('=')).filter(|(k, v)| k.trim().eq_ignore_ascii_case("domain") && !v.trim().is_empty()).last().map(|(_, v)| v.trim());
            assert_eq!(c.domain(), domain.map(|d| d.strip_prefix('.').unwrap_or(d)));
            let when = l.split(';').skip(1).filter_map(|a| a.split_once('=')).filter(|(k, _)| k.trim().eq_ignore_ascii_case("expires")).last().map(|(_, v)| v.trim());
            // The line as the origin writes it, but with the domain and the date as they were read.
            let mut w = c.clone();
            w.unset_expires();
            let mut t = w.to_string();
            if let Some(d) = domain.filter(|d| d.starts_with('.')) {
                let at = t.rfind("; Domain=").unwrap() + 9;
                t.replace_range(at..at + d.len() - 1, d);
            }
            if let Some(e) = when { t += "; Expires="; t += e; }
            // The package writes no line with a control character in it (RFC 6265, section 4.1.1).
            if t.bytes().any(|b| b < 32 || b == 127) { t = "no line".into(); }
            format!("[{}] [{}] {}{}{}{}{}{}{}{}{} {t}", c.name(), c.value(), c.secure().is_some() as u8, c.http_only().is_some() as u8, c.partitioned().is_some() as u8, p(path), p(domain),
                c.max_age().map_or(" -".into(), |a| format!(" {}", a.whole_seconds())),
                match c.same_site() { None => " -", Some(SameSite::Strict) => " s", Some(SameSite::Lax) => " l", Some(SameSite::None) => " n" }, p(when),
                when.and_then(|e| httpdate::parse_http_date(e.trim_matches(' ')).ok()).map_or(" -".into(), |t| format!(" {}", t.duration_since(std::time::UNIX_EPOCH).unwrap().as_secs())))
        }
    }
}
struct Dice(u64);
impl Dice {
    fn to(&mut self, n: usize) -> usize { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; (self.0 % n as u64) as usize }
    fn of<'a>(&mut self, a: &[&'a str]) -> &'a str { a[self.to(a.len())] }
}
const NAMES: [&str; 20] = ["Secure", "secure", "HttpOnly", "Partitioned", "Path", "PATH", "Domain", "domain", "Max-Age", "max-age", "SameSite", "samesite", "Expires", "x", "", "Path ", "maxage", "K\u{212a}", "Secur", "Securee"];
const VALUES: [&str; 30] = ["/", "/a b", "", "a.b", ".a.b", "0", "-1", "-", "12", "007", "9223372036854775807", "9223372036854775808", "99999999999999999999999", "1a", "+5", "strict", "Lax", "NONE", "nonee", "=", "a=b", "-0", "\u{e9}", "Sun, 06 Nov 1994 08:49:37 GMT", "--1", "\"q\"", "Wed, 21 Oct 2015 07:28:00 GMT", "Wed, 21-Oct-2015 07:28:00 GMT", "Sunday, 06-Nov-94 08:49:37 GMT", "Sun Nov  6 08:49:37 1994"];
const BLANKS: [&str; 10] = ["", "", "", "", " ", "  ", "\t", "\r", "\u{b}", "\u{c} "];
fn line(d: &mut Dice) -> String {
    let mut l = format!("{}{}{}{}{}{}", d.of(&BLANKS), d.of(&["a", "a", "a", "", "__Host-x", "__SECURE-", "__http-a", "__Host", "a b", "n%41"]), d.of(&BLANKS), d.of(&["=", "=", "=", "=", "=", "", "=="]), d.of(&BLANKS), d.of(&["v", "", "a=b", "\"q\"", "v w", "%41"]));
    l += d.of(&BLANKS);
    for _ in 0..d.to(7) {
        l += ";"; l += d.of(&BLANKS); l += d.of(&NAMES); l += d.of(&BLANKS);
        if d.to(6) > 0 { l += "="; l += d.of(&BLANKS); l += d.of(&VALUES); l += d.of(&BLANKS); }
    }
    l
}
fn main() {
    let a: Vec<String> = std::env::args().collect();
    if a.len() == 3 { let mut d = Dice(88172645463325252); for _ in 0..a[2].parse::<u64>().unwrap() { println!("{}", line(&mut d)); } return; }
    if a.len() == 2 {
        // The cases of the package: 100 of 50 lines.
        println!("# Written by tests/reference with the origin, cookie 0.18.4; the moments by httpdate 1.0.4.");
        let esc = |t: &str| t.bytes().map(|b| match b { b'\n' => "\\n".into(), b'\\' => "\\\\".into(), 32..=126 if b != b'|' => (b as char).to_string(), _ => format!("\\x{b:02x}") }).collect::<String>();
        let mut d = Dice(362436069);
        for _ in 0..100 {
            let ls: Vec<String> = (0..50).map(|_| line(&mut d)).collect();
            println!("r|{}|{}", esc(&(ls.join("\n") + "\n")), esc(&ls.iter().map(|l| answer(l) + "\n").collect::<String>()));
        }
        return;
    }
    let mut s = String::new(); std::io::stdin().read_to_string(&mut s).unwrap();
    let o: String = s.split_terminator('\n').map(|l| answer(l) + "\n").collect(); print!("{o}");
}
