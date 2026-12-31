//! Writes `reference.txt`: lines and the parts that the origin gives of each, in gotgan's format
//! `ARGS|STDIN|STDOUT`. With an argument it answers the lines of its input; with `many N` it
//! writes N lines to answer, and with `r` and `bases N` it does so for pairs of a base and a reference.
use fluent_uri::{component::Host, resolve::ResolveError, Uri, UriRef};
use std::io::Read;

fn part(o: Option<&str>) -> String {
    o.map_or("- ".into(), |s| format!("={s} "))
}

fn answer(l: &str) -> String {
    let Ok(u) = UriRef::parse(l) else { return "none".into() };
    let a = u.authority();
    let kind = match a.as_ref().map(|a| a.host_parsed()) {
        Some(Host::Ipv4 { .. }) => '4',
        Some(Host::Ipv6 { .. }) => '6',
        Some(Host::IpvFuture { .. }) => 'f',
        _ => 'n',
    };
    part(u.scheme().map(|s| s.as_str()))
        + &part(a.as_ref().and_then(|a| a.userinfo()).map(|s| s.as_str()))
        + &kind.to_string()
        + &part(a.as_ref().map(|a| a.host()))
        + &part(a.as_ref().and_then(|a| a.port()).map(|s| s.as_str()))
        + &part(Some(u.path().as_str()))
        + &part(u.query().map(|s| s.as_str()))
        + &part(u.fragment().map(|s| s.as_str()))
}

/// The address of `l` against `b`, or why there is none.
fn against(b: &str, l: &str) -> String {
    let (Ok(r), Ok(u)) = (UriRef::parse(b), UriRef::parse(l)) else { return "none".into() };
    if !r.has_scheme() {
        return "no scheme".into();
    }
    match u.resolve_against(&Uri::parse(b).unwrap()) {
        Ok(a) => format!("={a}"),
        Err(ResolveError::BaseWithFragment) => "fragment".into(),
        Err(_) => "opaque".into(),
    }
}

const STEPS: [&str; 20] = ["/", "/", "/", "a", "b", "..", "..", "../", "../", ".", "./", "%2e", "%2E.", ".%2e/", "...", "..a", "//", "%2F", "g", "%2e%2E/"];

fn base(d: &mut Dice) -> String {
    let steps = |d: &mut Dice| (0..d.to(8)).map(|_| d.of(&STEPS)).collect::<String>();
    let mut b = d.of(&["http://h/", "http://h/", "http://u@h:1/", "http://h", "a:/", "a:/", "a:", "s:b", "//h/", "x/"]).to_string();
    if !b.ends_with('h') {
        b += &steps(d);
    }
    b + d.of(&["", "", "", "?q", "?", "#f", "?q/../r"])
}

fn step(d: &mut Dice) -> String {
    let steps = (0..d.to(8)).map(|_| d.of(&STEPS)).collect::<String>();
    format!("{}{steps}{}", d.of(&["", "", "", "", "/", "//k", "//k/", "z:", "z:/", "http://m/"]), d.of(&["", "", "", "?y", "?", "#s", "#", "?y#s", "?a/../b"]))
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

const PIECES: [&str; 44] = [
    ":", ":", "/", "/", "//", "//", "?", "#", "@", "[", "]", "::", ".", "..", "%", "%41", "%zz", "%4", "a", "http", "ftp+x",
    "1", "0", "255", "256", "01", "1.2.3.4", "ffff", "12345", "v1.", "vF.x:y", "80", "example.com", "user:pw", "é", " ", "\\", "~",
    "!$&'()*+,;=", "-_", "[::1]", "[1:2:3:4:5:6:7:8]", "^", "\t",
];

fn six(d: &mut Dice) -> String {
    let n = d.to(10);
    let gap = d.to(12);
    let mut s = String::new();
    for i in 0..n {
        if i == gap {
            s += "::";
        } else if i > 0 && d.to(20) > 0 {
            s += ":";
        }
        let last = if d.to(9) == 0 { "12345" } else { "c" };
        s += d.of(&["1", "ab", "FFf", "0000", "1234", "7", "0", if i + 1 == n { "1.2.3.4" } else { "9" }, last]);
    }
    if n == gap || d.to(12) == 0 {
        s += "::";
    }
    s
}

fn line(d: &mut Dice) -> String {
    let mut l: String = match d.to(3) {
        0 => (0..d.to(9)).map(|_| d.of(&PIECES)).collect(),
        1 => format!("{}//{}{}{}{}", d.of(&["", "http:", "a+b.c-1:", "1a:", ":"]), d.of(&["", "u@", "u:p@", "%41@", "@", "a@b@"]),
            match d.to(4) { 0 => format!("[{}]", six(d)), 1 => (0..4).map(|_| d.of(&["0", "9", "10", "99", "255", "256", "300", "00", "1"])).collect::<Vec<_>>().join("."), 2 => d.of(&["", "h", "a.b", "[v1.a:b]", "[vg.a]", "[v.a]", "[V1f.]", "[]"]).into(), _ => d.of(&PIECES).into() },
            d.of(&["", ":", ":80", ":8a", ":080", "x"]), (0..d.to(5)).map(|_| d.of(&["/", "a", "?", "#", ":", "@", "%2f", "..", "é"])).collect::<String>()),
        _ => format!("//[{}]", six(d)),
    };
    if !l.is_empty() && l.is_ascii() && d.to(6) == 0 {
        let i = d.to(l.len());
        let mut b = l.into_bytes();
        b[i] = d.to(128) as u8;
        l = String::from_utf8(b).unwrap();
    }
    l.replace('\n', "~")
}

fn escaped(t: &str) -> String {
    t.bytes()
        .map(|c| match c {
            b'\\' => "\\\\".to_string(),
            b'\n' => "\\n".to_string(),
            b' '..=b'~' if c != b'|' => (c as char).to_string(),
            _ => format!("\\x{c:02x}"),
        })
        .collect()
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let mut d = Dice(88172645463325252);
    if a.len() == 3 {
        for _ in 0..a[2].parse::<u64>().unwrap() {
            if a[1] == "bases" {
                println!("{}\n{}", base(&mut d), step(&mut d));
            } else {
                println!("{}", line(&mut d));
            }
        }
        return;
    }
    if a.len() == 2 {
        let mut s = String::new();
        std::io::stdin().read_to_string(&mut s).unwrap();
        let ls: Vec<&str> = s.split_terminator('\n').collect();
        let out: String = if a[1] == "r" {
            ls.chunks(2).map(|p| against(p[0], p[1]) + "\n").collect()
        } else {
            ls.iter().map(|l| answer(l) + "\n").collect()
        };
        print!("{out}");
        return;
    }
    println!("# Written by tests/reference with the origin, fluent-uri 0.4.1.");
    let mut ls: Vec<String> = KNOWN.iter().map(|s| s.to_string()).collect();
    for b in (0..128u8).filter(|b| *b != b'\n') {
        let c = b as char;
        for f in ["", "a:", "//", "//u@", "//h/", "?", "#", "//[v1.", "//h:", "a"] {
            ls.push(format!("{f}{c}{}", if f.contains('[') { "]" } else { "" }));
        }
    }
    ls.extend((0..4000).map(|_| line(&mut d)));
    for c in ls.chunks(50) {
        let i: String = c.iter().map(|l| escaped(l) + "\\n").collect();
        let o: String = c.iter().map(|l| escaped(&answer(l)) + "\\n").collect();
        println!("|{i}|{o}");
    }
    let mut ps: Vec<(String, String)> = KNOWN.iter().flat_map(|l| ["http://a/b/c/d;p?q", "a:b", "a:/b", "http://h?q"].map(|b| (b.to_string(), l.to_string()))).collect();
    ps.extend((0..3000).map(|_| (base(&mut d), step(&mut d))));
    for c in ps.chunks(50) {
        let i: String = c.iter().map(|(b, l)| escaped(b) + "\\n" + &escaped(l) + "\\n").collect();
        let o: String = c.iter().map(|(b, l)| escaped(&against(b, l)) + "\\n").collect();
        println!("r|{i}|{o}");
    }
}

/// The examples of RFC 3986, sections 1.1.2, 3 and 5.4.
const KNOWN: [&str; 58] = [
    "ftp://ftp.is.co.za/rfc/rfc1808.txt", "http://www.ietf.org/rfc/rfc2396.txt", "ldap://[2001:db8::7]/c=GB?objectClass?one",
    "mailto:John.Doe@example.com", "news:comp.infosystems.www.servers.unix", "tel:+1-816-555-1212", "telnet://192.0.2.16:80/",
    "urn:oasis:names:specification:docbook:dtd:xml:4.1.2", "foo://example.com:8042/over/there?name=ferret#nose",
    "urn:example:animal:ferret:nose", "http://a/b/c/d;p?q", "g:h", "g", "./g", "g/", "/g", "//g", "?y", "g?y", "#s", "g#s", "g?y#s", ";x",
    "g;x", "g;x?y#s", "", ".", "./", "..", "../", "../g", "../..", "../../", "../../g", "../../../g", "../../../../g", "/./g", "/../g",
    "g.", ".g", "g..", "..g", "./../g", "./g/.", "g/./h", "g/../h", "g;x=1/./y", "g;x=1/../y", "g?y/./x", "g?y/../x", "g#s/./x",
    "g#s/../x", "http:g", "//[::ffff:1.2.3.4]:443", "a:b:c", "a/b:c", "//a:b:c", "//[::1]x",
];
