//! Asks the origin. Written by `rust2bmb --reference`: a function it could not serve is named below and
//! written by hand. The form of questions and answers is in `tools/reference/README.md`.
use std::io::{Read, Write};

fn put(o: &mut Vec<u8>, s: &[u8]) {
    o.extend(format!("{}\n", s.len()).bytes());
    o.extend(s);
}

fn text(a: &[u8]) -> &str {
    std::str::from_utf8(a).expect("an argument that is text")
}

fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    let mut s = Vec::new();
    std::io::stdin().read_to_end(&mut s).expect("the questions");
    let mut out = std::io::BufWriter::new(std::io::stdout());
    for q in s.split(|&c| c == 30).filter(|q| !q.is_empty()) {
        let a: Vec<&[u8]> = q.split(|&c| c == 31).collect();
        let r = std::panic::catch_unwind(|| {
            let mut o = Vec::new();
            answer(&a, &mut o);
            o
        });
        let r = r.unwrap_or_else(|_| b"P".to_vec());
        write!(out, "{}\n", r.len()).unwrap();
        out.write_all(&r).unwrap();
    }
}

fn answer(a: &[&[u8]], o: &mut Vec<u8>) {
    if text(a[0]) == "make" {
        o.push(b'S');
        return put(
            o,
            diffy::create_patch(text(a[1]), text(a[2]))
                .to_string()
                .as_bytes(),
        );
    }
    let p = match diffy::Patch::from_str(text(a[1])) {
        Ok(p) => p,
        Err(_) => return o.push(b'N'),
    };
    match text(a[0]) {
        "read" => {
            o.push(b'S');
            for (c, n) in [(b'o', p.original()), (b'n', p.modified())] {
                if let Some(n) = n {
                    o.push(c);
                    put(o, n.as_bytes());
                }
            }
            for h in p.hunks() {
                o.push(b'@');
                let (l, r) = (h.old_range(), h.new_range());
                for n in [l.start(), l.len(), r.start(), r.len()] {
                    o.extend(format!("{n};").bytes());
                }
                for l in h.lines() {
                    let (c, t) = match l {
                        diffy::Line::Context(t) => (b' ', t),
                        diffy::Line::Delete(t) => (b'-', t),
                        diffy::Line::Insert(t) => (b'+', t),
                    };
                    o.push(c);
                    put(o, t.as_bytes());
                }
            }
        }
        "apply" => match diffy::apply(text(a[2]), &p) {
            Ok(t) => {
                o.push(b'S');
                put(o, t.as_bytes());
            }
            Err(e) => {
                o.push(b'E');
                let n: String = e
                    .to_string()
                    .chars()
                    .filter(|c| c.is_ascii_digit())
                    .collect();
                o.extend(format!("{n};").bytes());
            }
        },
        f => panic!("no function {f}"),
    }
}
