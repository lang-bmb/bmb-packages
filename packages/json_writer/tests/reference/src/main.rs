//! Answers the asks that `tests/driver.bmb` reads, with the origin crate. Every ask must be whole and in order:
//! the origin does not refuse a wrong order, so what it would answer there is not compared.
//! Two things the origin writes in another way are turned into the port's: `\/` is `/`, and a `\u` has small digits.

use json_writer::{JSONWriter, JSONWriterValue, Null, PrettyJSONWriter};
use std::io::{Read, Write};

fn unhex(s: &str) -> String {
    let b: Vec<u8> = (0..s.len() / 2).map(|i| u8::from_str_radix(&s[2 * i..2 * i + 2], 16).unwrap()).collect();
    String::from_utf8_lossy(&b).into_owned()
}

fn words<W: JSONWriter>(w: &mut W, ask: &str) {
    // What is open: whether it is an object, and whether it is empty.
    let mut open: Vec<(bool, bool)> = Vec::new();
    for word in ask.split_terminator(' ') {
        let (c, rest) = word.split_at(1);
        match c {
            "p" => continue,
            "]" => {
                match open.pop().unwrap() {
                    (true, empty) => w.json_end_object(empty),
                    (false, empty) => w.json_end_array(empty),
                }
                continue;
            }
            "k" => {
                let top = open.last_mut().unwrap();
                w.json_object_key(&unhex(rest), top.1);
                top.1 = false;
                continue;
            }
            _ => {}
        }
        if let Some(top) = open.last_mut() {
            if !top.0 {
                w.json_begin_array_value(top.1);
                top.1 = false;
            }
        }
        match c {
            "[" => {
                w.json_begin_array();
                open.push((false, true));
            }
            "{" => {
                w.json_begin_object();
                open.push((true, true));
            }
            "s" => w.json_string(&unhex(rest)),
            "i" => rest.parse::<i64>().unwrap().write_json(w),
            "n" => w.json_fragment(rest),
            "0" => Null().write_json(w),
            _ => (c == "t").write_json(w),
        }
    }
}

fn turned(s: &str) -> String {
    let mut out = String::new();
    let mut it = s.chars();
    while let Some(c) = it.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        match it.next().unwrap() {
            '/' => out.push('/'),
            'u' => {
                out.push_str("\\u");
                for _ in 0..4 {
                    out.push(it.next().unwrap().to_ascii_lowercase());
                }
            }
            e => {
                out.push('\\');
                out.push(e);
            }
        }
    }
    out
}

fn main() {
    let mut s = String::new();
    std::io::stdin().read_to_string(&mut s).unwrap();
    let mut all = String::new();
    for ask in s.split_terminator('\x1e') {
        let mut text = String::new();
        if ask.starts_with('p') {
            words(&mut PrettyJSONWriter::new(&mut text), ask);
        } else {
            words(&mut text, ask);
        }
        all.push_str(&turned(&text));
        all.push('\x1e');
    }
    std::io::stdout().write_all(all.as_bytes()).unwrap();
}
