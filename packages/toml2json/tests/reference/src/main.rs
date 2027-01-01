//! Reads texts, each up to a byte 30, and writes each as JSON with the `convert` of the origin's
//! `examples/toml2json.rs`, or a line that begins with `!` when it is not read.
use serde_json::Value as Json;
use std::io::{Read, Write};
use toml::Value as Toml;

fn convert(toml: Toml) -> Option<Json> {
    Some(match toml {
        Toml::String(s) => Json::String(s),
        Toml::Integer(i) => Json::Number(i.into()),
        Toml::Float(f) => Json::Number(serde_json::Number::from_f64(f)?),
        Toml::Boolean(b) => Json::Bool(b),
        Toml::Array(arr) => Json::Array(arr.into_iter().map(convert).collect::<Option<_>>()?),
        Toml::Table(table) => {
            let mut m = serde_json::Map::new();
            for (k, v) in table {
                m.insert(k, convert(v)?);
            }
            Json::Object(m)
        }
        Toml::Datetime(dt) => Json::String(dt.to_string()),
    })
}

fn main() {
    let mut s = Vec::new();
    std::io::stdin().read_to_end(&mut s).unwrap();
    let mut out = Vec::new();
    for t in s.split_inclusive(|b| *b == 30).filter(|t| t.ends_with(&[30])) {
        let v = std::str::from_utf8(&t[..t.len() - 1]).ok().and_then(|t| toml::from_str::<Toml>(t).ok());
        match v.map(convert) {
            None => out.extend_from_slice(b"!read"),
            Some(None) => out.extend_from_slice(b"!number"),
            Some(Some(j)) => out.extend_from_slice(serde_json::to_string_pretty(&j).unwrap().as_bytes()),
        }
        out.push(b'\n');
        out.push(30);
    }
    std::io::stdout().write_all(&out).unwrap();
}
