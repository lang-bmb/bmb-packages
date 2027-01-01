use std::io::{Read, Write};
use unicode_segmentation::UnicodeSegmentation;
// Answers as `tests/driver.bmb` does.
fn main() {
    let mut s = String::new();
    std::io::stdin().read_to_string(&mut s).unwrap();
    let words = !s.starts_with('g');
    let star = s.starts_with('w');
    let mut o = String::new();
    for t in s[1..].split_terminator('\u{1e}') {
        let mut end = 0;
        if words {
            for p in t.split_word_bounds() {
                end += p.len();
                let is = star && p.unicode_words().next().is_some();
                o += &format!("{end}{} ", if is { "*" } else { "" });
            }
        } else {
            for p in t.graphemes(true) {
                end += p.len();
                o += &format!("{end} ");
            }
        }
        o.push('\n');
    }
    std::io::stdout().write_all(o.as_bytes()).unwrap();
}
