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
    let Ok(path) = serde_json_path::JsonPath::parse(text(a[1])) else {
        return o.push(b'E');
    };
    let Ok(doc) = serde_json::from_slice::<serde_json::Value>(a[2]) else {
        return o.push(b'J');
    };
    match text(a[0]) {
        "paths" => {
            for n in path.query_located(&doc).iter() {
                o.extend(format!("{}\n", n.location()).bytes());
            }
        }
        "query" => {
            let all: Vec<_> = path.query(&doc).iter().map(|v| v.to_string()).collect();
            o.extend(format!("[{}]", all.join(",")).bytes());
        }
        f => panic!("no function {f}"),
    }
}
