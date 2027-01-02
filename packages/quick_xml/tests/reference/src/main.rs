//! What the origin gives for the texts of stdin, which stand with a byte 0
//! between them: a line for each event, or one for the first error.
use quick_xml::errors::{Error, IllFormedError, SyntaxError};
use quick_xml::escape::resolve_xml_entity;
use quick_xml::events::attributes::{AttrError, Attributes};
use quick_xml::events::Event;
use quick_xml::reader::Reader;
use std::io::{Read, Write};

/// The attributes in `x`, which begins at `f`, up to the first that is wrong.
fn attributes(x: &str, f: usize, a: Attributes) -> String {
    let place = |t: &str| t.as_ptr() as usize - x.as_ptr() as usize + f;
    let mut out = String::new();
    for r in a {
        match r {
            Ok(a) => {
                let (k, v): (&str, &str) = (a.key.as_ref(), a.value.as_ref());
                let (at, from) = (place(k), place(v));
                out += &format!(" [ {} {} {} {} ]", at, at + k.len(), from, from + v.len());
            }
            Err(w) => {
                out += &match w {
                    AttrError::ExpectedEq(p) => format!(" equals {}", p + f),
                    AttrError::ExpectedName(p) => format!(" name {}", p + f),
                    AttrError::ExpectedValue(p) => format!(" value {}", p + f),
                    AttrError::UnquotedValue(p) => format!(" unquoted {}", p + f),
                    AttrError::ExpectedQuote(p, _) => format!(" quote {}", p + f),
                    AttrError::Duplicated(p, q) => format!(" same {} {}", p + f, q + f),
                };
                break;
            }
        }
    }
    out
}

fn show(s: &[u8]) -> String {
    let mut r = Reader::from_reader(s);
    let mut lines: Vec<(String, usize, String)> = Vec::new();
    let mut open: Vec<usize> = Vec::new();
    // The origin counts from behind a byte order mark
    let mark = if s.starts_with(b"\xef\xbb\xbf") { 3 } else { 0 };
    loop {
        let at = r.buffer_position() as usize + mark;
        let e = r.read_event();
        let to = r.buffer_position() as usize + mark;
        let k = lines.len();
        let mut mate = k;
        let (sort, from, len, name) = match &e {
            Ok(Event::Eof) => break,
            Ok(Event::Start(x)) => {
                open.push(k);
                ("Start", 1, x.len(), x.name().as_ref().len())
            }
            Ok(Event::Empty(x)) => ("Empty", 1, x.len(), x.name().as_ref().len()),
            Ok(Event::End(x)) => {
                mate = open.pop().unwrap();
                lines[mate].1 = k;
                ("End", 2, x.len(), x.len())
            }
            Ok(Event::Text(x)) => ("Text", 0, x.len(), 0),
            Ok(Event::GeneralRef(x)) => ("Ref", 1, x.len(), x.len()),
            Ok(Event::Comment(x)) => ("Comment", 4, x.len(), 0),
            Ok(Event::CData(x)) => ("Data", 9, x.len(), 0),
            Ok(Event::PI(x)) => ("Instruction", 2, x.len(), x.target().len()),
            Ok(Event::Decl(x)) => ("Declaration", 2, x.len(), 3),
            Ok(Event::DocType(x)) => ("Type", to - at - 1 - x.len(), x.len(), 0),
            Err(w) => {
                // Of <!- and the like the origin says that they do not end
                let like = |t: &[u8]| {
                    s[at..].len() >= t.len() && s[at..at + t.len()].eq_ignore_ascii_case(t)
                };
                let n = match w {
                    Error::Syntax(SyntaxError::UnclosedComment) if !like(b"<!--") => "Mark",
                    Error::Syntax(SyntaxError::UnclosedCData) if !like(b"<![CDATA[") => "Mark",
                    Error::Syntax(SyntaxError::UnclosedDoctype) if !like(b"<!DOCTYPE") => "Mark",
                    Error::Syntax(
                        SyntaxError::UnclosedTag
                        | SyntaxError::UnclosedSingleQuotedAttributeValue
                        | SyntaxError::UnclosedDoubleQuotedAttributeValue,
                    ) => "Tag",
                    Error::Syntax(SyntaxError::UnclosedComment) => "Comment",
                    Error::Syntax(SyntaxError::UnclosedCData) => "Data",
                    Error::Syntax(SyntaxError::UnclosedPI) => "Instruction",
                    Error::Syntax(SyntaxError::UnclosedXmlDecl) => "Instruction",
                    Error::Syntax(SyntaxError::UnclosedDoctype) => "Type",
                    Error::Syntax(SyntaxError::InvalidBangMarkup) => "Mark",
                    Error::IllFormed(IllFormedError::MissingDoctypeName) => "Name",
                    Error::IllFormed(IllFormedError::UnclosedReference) => "Ref",
                    Error::IllFormed(IllFormedError::UnmatchedEndTag(_)) => "Unmatched",
                    Error::IllFormed(IllFormedError::MismatchedEndTag { .. }) => "Mismatched",
                    _ => "other",
                };
                return format!("error {} {}\n", n, at);
            }
        };
        let f = at + from;
        let code = match &e {
            Ok(Event::GeneralRef(x)) => match (x.resolve_char_ref(), resolve_xml_entity(x)) {
                (Ok(Some(c)), _) => format!(" {}", c as u32),
                (_, Some(t)) => format!(" {}", t.as_bytes()[0]),
                _ => " none".to_string(),
            },
            Ok(Event::Start(x) | Event::Empty(x)) => attributes(x, f, x.attributes()),
            Ok(Event::Decl(x)) => attributes(x, f, Attributes::new(x, 3)),
            _ => String::new(),
        };
        lines.push((
            format!("{} {} {} {} {} {}", sort, at, to, f, f + len, f + name),
            mate,
            code,
        ));
    }
    lines
        .iter()
        .map(|(l, m, c)| format!("{} {}{}\n", l, m, c))
        .collect()
}

fn main() {
    let mut v = Vec::new();
    std::io::stdin().read_to_end(&mut v).unwrap();
    let mut out = String::new();
    for t in v.split(|b| *b == 0) {
        out.push_str(&show(t));
        out.push_str(".\n");
    }
    std::io::stdout().write_all(out.as_bytes()).unwrap();
}
