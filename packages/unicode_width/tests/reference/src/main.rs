use std::io::{Read, Write};
use unicode_width::{UnicodeWidthChar, UnicodeWidthStr};
// Answers as `tests/driver.bmb` does; the surrogates, which are no char, as U+FFFD.
fn main() {
    let mut s = String::new();
    std::io::stdin().read_to_string(&mut s).unwrap();
    let mut o = String::new();
    if s == "all" {
        for c in 0..0x110000u32 {
            let c = char::from_u32(c).unwrap_or('\u{fffd}');
            for w in [c.width(), c.width_cjk()] {
                o += &w.map_or("-".to_string(), |w| w.to_string());
            }
        }
    }
    for t in s.split_inclusive('\u{1e}') {
        if let Some(t) = t.strip_suffix('\u{1e}') {
            o += &format!("{} {}\n", t.width(), t.width_cjk());
        }
    }
    std::io::stdout().write_all(o.as_bytes()).unwrap();
}
