//! Reads texts, each up to a byte 30, and writes the value of each as tests/driver.bmb's reader needs it:
//! a table as `{` name value .. `}`, an array as `[` value .. `]`, the rest as a letter and its text.
use std::io::{Read, Write};
use toml::Value;

fn show(out: &mut Vec<u8>, s: &[u8]) {
    for &b in s {
        if b > 32 && b < 127 && b != b'%' {
            out.push(b);
        } else {
            out.extend_from_slice(format!("%{b:02x}").as_bytes());
        }
    }
}

fn put(out: &mut Vec<u8>, v: &Value) {
    match v {
        Value::String(s) => {
            out.extend_from_slice(b"1 ");
            show(out, s.as_bytes());
        }
        Value::Integer(n) => out.extend_from_slice(format!("2 {n}").as_bytes()),
        Value::Float(x) => out.extend_from_slice(format!("2 f{:016x}", x.to_bits()).as_bytes()),
        Value::Datetime(d) => {
            out.extend_from_slice(b"3 ");
            show(out, d.to_string().as_bytes());
        }
        Value::Boolean(b) => out.extend_from_slice(format!("4 {b}").as_bytes()),
        Value::Array(a) => {
            out.extend_from_slice(b"[ ");
            for x in a {
                put(out, x);
            }
            out.extend_from_slice(b"]");
        }
        Value::Table(t) => {
            out.extend_from_slice(b"{ ");
            for (k, x) in t {
                out.push(b'=');
                show(out, k.as_bytes());
                out.push(b' ');
                put(out, x);
            }
            out.extend_from_slice(b"}");
        }
    }
    out.push(b' ');
}

fn main() {
    let mut s = Vec::new();
    std::io::stdin().read_to_end(&mut s).unwrap();
    let mut out = Vec::new();
    for t in s.split_inclusive(|b| *b == 30).filter(|t| t.ends_with(&[30])) {
        let t = &t[..t.len() - 1];
        match std::str::from_utf8(t).ok().and_then(|t| t.parse::<toml::Table>().ok()) {
            Some(d) => put(&mut out, &Value::Table(d)),
            None => out.extend_from_slice(b"no"),
        }
        out.push(b'\n');
    }
    std::io::stdout().write_all(&out).unwrap();
}
