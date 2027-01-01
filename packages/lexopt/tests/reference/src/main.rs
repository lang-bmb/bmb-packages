//! Answers the asks that tests/driver.bmb reads, in the same form, with the origin crate.
use lexopt::{Arg, Error, Parser};
use std::io::{Read, Write};

fn fault(out: &mut String, e: Error) {
    match e {
        Error::MissingValue { option } => out.push_str(&format!("!{}\n", option.unwrap_or_default())),
        Error::UnexpectedValue { option, value } => {
            out.push_str(&format!("?{}\n {}\n", option, value.to_string_lossy()))
        }
        e => panic!("{e}"),
    }
}

fn act(out: &mut String, p: &mut Parser, k: char) -> bool {
    match k {
        'v' => match p.value() {
            Ok(v) => out.push_str(&format!("={}\n", v.to_string_lossy())),
            Err(e) => {
                fault(out, e);
                return false;
            }
        },
        'o' => match p.optional_value() {
            None => out.push_str("0\n"),
            Some(v) => out.push_str(&format!("={}\n", v.to_string_lossy())),
        },
        'u' => match p.next() {
            Ok(None) => {
                out.push_str(".\n");
                return false;
            }
            Ok(Some(a)) => out.push_str(&format!("~{}\n", a.unexpected())),
            Err(e) => out.push_str(&format!("~{e}\n")),
        },
        _ => match p.next() {
            Ok(None) => {
                out.push_str(".\n");
                return false;
            }
            Ok(Some(Arg::Short(c))) => out.push_str(&format!("-{c}\n")),
            Ok(Some(Arg::Long(n))) => out.push_str(&format!("+{n}\n")),
            Ok(Some(Arg::Value(v))) => out.push_str(&format!(":{}\n", v.to_string_lossy())),
            Err(e) => fault(out, e),
        },
    }
    true
}

fn main() {
    let mut s = Vec::new();
    std::io::stdin().read_to_end(&mut s).unwrap();
    let s = String::from_utf8(s).unwrap();
    let mut out = String::new();
    for ask in s.split_inclusive('\x1e').filter(|t| t.ends_with('\x1e')) {
        let ask = &ask[..ask.len() - 1];
        let mut parts = ask.split('\x1f');
        let plan: Vec<char> = parts.next().unwrap().chars().collect();
        let mut p = Parser::from_args(parts);
        for step in 0..ask.len() + 200 {
            let k = *plan.get(step).or(plan.last()).unwrap_or(&'n');
            if !act(&mut out, &mut p, k) {
                break;
            }
        }
        out.push('\x1e');
    }
    std::io::stdout().write_all(out.as_bytes()).unwrap();
}
