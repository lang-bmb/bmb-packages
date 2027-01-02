//! What the origin writes for the texts of stdin, which stand with a byte 0
//! between them: each as the text of an element and as the value of an attribute.
use quick_xml::escape::escape;
use quick_xml::events::BytesStart;
use std::io::{Read, Write};

fn main() {
    let mut v = String::new();
    std::io::stdin().read_to_string(&mut v).unwrap();
    let mut out = String::new();
    for t in v.split('\0') {
        let mut e = BytesStart::new("a");
        e.push_attribute(("b", t));
        let e: &str = &e;
        out.push_str(&format!(
            "{}\n{}\n.\n",
            escape(t),
            &e["a b=\"".len()..e.len() - 1]
        ));
    }
    std::io::stdout().write_all(out.as_bytes()).unwrap();
}
