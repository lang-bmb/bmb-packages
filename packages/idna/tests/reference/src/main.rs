use idna::uts46::{AsciiDenyList, DnsLength, Hyphens, Uts46};
use std::io::{Read, Write};

// Answers as `tests/driver.bmb` does, U+FFFD for every error.
fn main() {
    let mut s = String::new();
    std::io::stdin().read_to_string(&mut s).unwrap();
    let mut o = String::new();
    for l in s.split_inclusive('\n') {
        let Some(l) = l.strip_suffix('\n') else { break };
        if !l.is_empty() {
            let strict = l.as_bytes()[0] == b's';
            let (hyphens, deny, length) = if strict {
                (Hyphens::Check, AsciiDenyList::STD3, DnsLength::Verify)
            } else {
                (Hyphens::Allow, AsciiDenyList::EMPTY, DnsLength::Ignore)
            };
            match Uts46::new().to_ascii(&l.as_bytes()[1..], deny, hyphens, length) {
                Ok(a) => o += &a,
                Err(_) => o.push('\u{fffd}'),
            }
            o.push('\t');
            let (u, e) = Uts46::new().to_unicode(&l.as_bytes()[1..], deny, hyphens);
            if e.is_ok() {
                o += &u;
            } else {
                o.push('\u{fffd}');
            }
        }
        o.push('\n');
    }
    std::io::stdout().write_all(o.as_bytes()).unwrap();
}
