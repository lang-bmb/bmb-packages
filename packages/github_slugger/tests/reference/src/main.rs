use std::io::{Read, Write};

// Answers as `tests/driver.bmb` does, with the anchors of comrak.
fn main() {
    let mut s = Vec::new();
    std::io::stdin().read_to_end(&mut s).unwrap();
    let mut o = String::new();
    for l in s.split_inclusive(|b| *b == 255) {
        let mut g = comrak::Anchorizer::new();
        for t in std::str::from_utf8(&l[..l.len() - 1]).unwrap().split_terminator('\n') {
            o.push_str(&g.anchorize(t));
            o.push('\n');
        }
        o.push('\n');
    }
    std::io::stdout().write_all(o.as_bytes()).unwrap();
}
