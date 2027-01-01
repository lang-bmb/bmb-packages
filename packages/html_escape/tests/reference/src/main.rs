use html_escape as h;
use std::io::{Read, Write};

// Answers as `tests/driver.bmb` does, but for the manners of a browser, which the crate does not have.
fn main() {
    let mut s = Vec::new();
    std::io::stdin().read_to_end(&mut s).unwrap();
    let mut o = String::new();
    for l in s.split_inclusive(|b| *b == 255) {
        let t = std::str::from_utf8(&l[1..l.len() - 1]).unwrap();
        let a = match l[0] {
            b'm' => h::encode_text_minimal(t),
            b't' => h::encode_text(t),
            b'd' => h::encode_double_quoted_attribute(t),
            b's' => h::encode_single_quoted_attribute(t),
            b'q' => h::encode_quoted_attribute(t),
            b'a' => h::encode_safe(t),
            b'u' => h::encode_unquoted_attribute(t),
            _ => h::decode_html_entities(t),
        };
        o += &a.replace('\\', "\\\\").replace('\n', "\\n");
        o.push('\n');
    }
    std::io::stdout().write_all(o.as_bytes()).unwrap();
}
