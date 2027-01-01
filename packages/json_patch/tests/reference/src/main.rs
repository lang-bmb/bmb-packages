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
    let Ok(one) = serde_json::from_slice::<serde_json::Value>(a[1]) else {
        return o.push(b'E');
    };
    match text(a[0]) {
        "apply" => {
            let Ok(p) = serde_json::from_slice::<json_patch::Patch>(a[2]) else {
                return o.push(b'E');
            };
            let mut doc = one;
            match json_patch::patch(&mut doc, &p) {
                Ok(()) => o.extend(doc.to_string().bytes()),
                Err(_) => o.push(b'E'),
            }
        }
        "diff" => {
            let Ok(two) = serde_json::from_slice::<serde_json::Value>(a[2]) else {
                return o.push(b'E');
            };
            let p = json_patch::diff(&one, &two);
            o.extend(serde_json::to_string(&p).unwrap().bytes());
        }
        f => panic!("no function {f}"),
    }
}
