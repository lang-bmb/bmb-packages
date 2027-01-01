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
    match text(a[0]) {
        "punycode::decode_to_string" => match idna::punycode::decode_to_string(text(a[1])) {
            None => o.push(b'N'),
            Some(v1) => {
                o.push(b'S');
                put(o, str::as_bytes(AsRef::<str>::as_ref(&v1)));
            }
        },
        "punycode::decode" => match idna::punycode::decode(text(a[1])) {
            None => o.push(b'N'),
            Some(v1) => {
                o.push(b'S');
                {
                    let l = v1;
                    o.extend(format!("[{};", l.len()).bytes());
                    for v2 in l {
                        o.extend(format!("{};", v2 as u32).bytes());
                    }
                }
            }
        },
        "punycode::encode_str" => match idna::punycode::encode_str(text(a[1])) {
            None => o.push(b'N'),
            Some(v1) => {
                o.push(b'S');
                put(o, str::as_bytes(AsRef::<str>::as_ref(&v1)));
            }
        },
        // by hand: punycode::encode: fn encode(input: &[char]) -> Option<String>
        f => panic!("no function {f}"),
    }
}
