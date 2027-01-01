use std::io::{Read, Write};
use url::{ParseError, Url};

// Answers as `tests/driver.bmb` does, U+FFFD for every error.
fn read(base: &str, text: &str) -> Result<Url, ParseError> {
    if base.is_empty() {
        Url::parse(text)
    } else {
        Url::parse(base)?.join(text)
    }
}

fn main() {
    let mut s = Vec::new();
    std::io::stdin().read_to_end(&mut s).unwrap();
    let mut o = String::new();
    for l in s.split_inclusive(|b| *b == 255) {
        let m = l.iter().position(|b| *b == 254).unwrap();
        let base = std::str::from_utf8(&l[..m]).unwrap();
        let text = std::str::from_utf8(&l[m + 1..l.len() - 1]).unwrap();
        match read(base, text) {
            Ok(u) => {
                let host = u.host_str().map(|h| format!("={h}")).unwrap_or_default();
                let port = u.port().map(|p| p.to_string()).unwrap_or_default();
                let query = u.query().map(|q| format!("?{q}")).unwrap_or_default();
                let fragment = u.fragment().map(|f| format!("#{f}")).unwrap_or_default();
                let (scheme, name, path) = (u.scheme(), u.username(), u.path());
                let password = u.password().unwrap_or("");
                o += &format!("{u}\t{scheme}\t{name}\t{password}\t{host}\t{port}\t{path}\t{query}\t{fragment}\n");
            }
            Err(_) => o += "\u{fffd}\n",
        }
    }
    std::io::stdout().write_all(o.as_bytes()).unwrap();
}
