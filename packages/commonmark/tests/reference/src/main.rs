use std::io::{Read, Write};

// Answers as `tests/driver.bmb` does for the letter `h`, with pulldown-cmark, or with comrak when that is the argument; for the letter `H` with
// comrak when it is `github`.
fn main() {
    let which = std::env::args().nth(1).unwrap_or_default();
    let mut s = Vec::new();
    std::io::stdin().read_to_end(&mut s).unwrap();
    let mut o = String::new();
    for l in s.split_inclusive(|b| *b == 255) {
        let t = std::str::from_utf8(&l[1..l.len() - 1]).unwrap();
        let mut a = String::new();
        if which == "comrak" || which == "github" {
            let mut p = comrak::Options::default();
            p.render.r#unsafe = true;
            if which == "github" {
                p.extension.table = true;
                p.extension.strikethrough = true;
                p.extension.tasklist = true;
            }
            a = comrak::markdown_to_html(t, &p);
        } else {
            pulldown_cmark::html::push_html(&mut a, pulldown_cmark::Parser::new(t));
        }
        o += &a.replace('\\', "\\\\").replace('\n', "\\n");
        o.push('\n');
    }
    std::io::stdout().write_all(o.as_bytes()).unwrap();
}
