//! Plays stories with the origin: each line of the input is one, its events parted by `~`, the fields of an event by `^`.
//! `S^scheme^host^path^line` is an answer with a Set-Cookie line, `G^scheme^host^path` a request, `D^text` a date.
//! `many N` writes N stories, `cases` the cases of the package.
use cookie_store::{CookieError, CookieStore, StoreAction};
use std::io::Read;
struct Dice(u64);
impl Dice {
    fn to(&mut self, n: usize) -> usize { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; (self.0 % n as u64) as usize }
    fn of<'a>(&mut self, a: &[&'a str]) -> &'a str { a[self.to(a.len())] }
}
const SCHEMES: [&str; 5] = ["http", "https", "https", "https", "ftp"];
const HOSTS: [&str; 9] = ["example.com", "www.example.com", "a.www.example.com", "xample.com", "com", "1.2.3.4", "2.3.4", "[::1]", "example.org"];
const PATHS: [&str; 9] = ["/", "/docs", "/docs/", "/docs/web", "/docs/web/x", "/docsweb", "/x", "/docs//a", "/d"];
const DOMAINS: [&str; 14] = ["example.com", ".example.com", "EXAMPLE.com", "..example.com", "www.example.com", ".www.example.com", "com", ".", "", "xample.com", "3.4", "1.2.3.4", "example.com.", "[::1]"];
const DATES: [&str; 8] = ["Wed, 21 Oct 2015 07:28:00 GMT", "Fri, 21-Oct-2095 07:28:00 GMT", "Fri, 21 Oct 2095 07:28:00 GMT", "Sunday, 06-Nov-94 08:49:37 GMT", "Sun Nov  6 08:49:37 1994", "soon", "", "21 Oct 2095 07:28:00 GMT"];
const TOKENS: [&str; 36] = ["08:49:37", "8:9:7", "23:59:59", "24:00:00", "1:2:3x", "1:2", "1:2:345", "123:4:5", "06", "6", "31", "29", "30", "0", "32", "6th", "1994", "94", "69", "70", "1601", "1600", "0070", "12345", "2015z", "Nov", "NOVember", "feb", "Jun", "JUL", "Ma", "Sun", "GMT", "+0100", "2000", "\u{e9}"];
const BETWEEN: [&str; 9] = [" ", " ", " ", "-", ", ", "/", "\t", "\u{1}", ":"];
fn story(d: &mut Dice) -> String {
    let mut es = vec![];
    for _ in 0..2 + d.to(7) {
        let at = format!("{}^{}^{}", d.of(&SCHEMES), d.of(&HOSTS), d.of(&PATHS));
        if d.to(5) < 2 { es.push(format!("G^{at}")); continue; }
        let mut l = format!("{}={}", d.of(&["a", "a", "b", "c"]), d.of(&["1", "2", "", "x=y", "v w"]));
        if d.to(3) == 0 { l += &format!("; Domain={}", d.of(&DOMAINS)); }
        if d.to(3) == 0 { l += &format!("; Path={}", d.of(&["/", "/docs", "/docs/", "docs", "", "/DOCS", "/docs/web"])); }
        if d.to(5) == 0 { l += "; Secure"; }
        if d.to(5) == 0 { l += "; HttpOnly"; }
        if d.to(5) == 0 { l += &format!("; Max-Age={}", d.of(&["0", "-5", "1000", "99999999999999999", "x"])); }
        if d.to(5) == 0 { l += &format!("; Expires={}", d.of(&DATES)); }
        es.push(format!("S^{at}^{l}"));
    }
    if d.to(4) == 0 { let mut t = String::from("D^"); for _ in 0..4 + d.to(4) { t += d.of(&TOKENS); t += d.of(&BETWEEN); } es.push(t); }
    for h in ["example.com", "www.example.com", "1.2.3.4"] { es.push(format!("G^https^{h}^{}", d.of(&PATHS))); }
    es.join("~")
}
fn play(l: &str) -> String {
    let mut st = CookieStore::default();
    l.split('~').map(|e| {
        let f: Vec<&str> = e.split('^').collect();
        if f[0] == "D" { return rfc_6265::date::parse_cookie_date(f[1]).map_or("-".into(), |t| t.unix_timestamp().to_string()); }
        let u = url::Url::parse(&format!("{}://{}{}", f[1], f[2], f[3])).unwrap();
        if f[0] == "G" {
            let mut v: Vec<String> = st.get_request_values(&u).map(|(n, v)| format!("{n}={v}")).collect(); v.sort(); return format!("[{}]", v.join("; "));
        }
        // The origin keeps a cookie that it took away, as a void one, and says of the next one that it replaced it.
        let kept = st.iter_unexpired().count();
        match st.parse(f[4], &u) {
            Ok(StoreAction::Inserted) => "added", Ok(StoreAction::UpdatedExisting) if st.iter_unexpired().count() > kept => "added", Ok(StoreAction::UpdatedExisting) => "replaced", Ok(StoreAction::ExpiredExisting) => "removed",
            Err(CookieError::NonHttpScheme) => "http", Err(CookieError::DomainMismatch) => "domain", Err(CookieError::Expired) => "nothing", Err(e) => panic!("{e:?}"),
        }.into()
    }).collect::<Vec<String>>().join("|")
}
fn main() {
    let a: Vec<String> = std::env::args().collect();
    if a.len() == 3 { let mut d = Dice(88172645463325252); for _ in 0..a[2].parse::<u64>().unwrap() { println!("{}", story(&mut d)); } return; }
    if a.len() == 2 {
        println!("# Written by tests/reference with the origin, cookie_store 0.22.1; the dates by rfc_6265 0.1.1.");
        let esc = |t: &str| t.bytes().map(|b| match b { b'\n' => "\\n".into(), b'\\' => "\\\\".into(), 32..=126 if b != b'|' => (b as char).to_string(), _ => format!("\\x{b:02x}") }).collect::<String>();
        let mut d = Dice(362436069);
        for _ in 0..100 { let ls: Vec<String> = (0..6).map(|_| story(&mut d)).collect(); println!("r|{}|{}", esc(&(ls.join("\n") + "\n")), esc(&ls.iter().map(|l| play(l) + "\n").collect::<String>())); }
        return;
    }
    let mut s = String::new(); std::io::stdin().read_to_string(&mut s).unwrap();
    let o: String = s.split_terminator('\n').map(|l| play(l) + "\n").collect(); print!("{o}");
}
