//! The two programs that a comparison with the origin needs, written from its
//! signatures: one in Rust that asks the origin, and the driver in BMB that
//! asks the port. Both read the same questions and write the same form, so
//! `tools/reference/compare.py` can draw questions, compare the answers and
//! store them as cases.
//!
//! A question is the name of a function and its arguments, each ended by a
//! byte 31; a byte 30 ends the question. An answer is the number of its
//! bytes, a line end, and the bytes: a text is written the same way inside
//! it, a number or a character ends with `;`, a `bool` is `T` or `F`, an
//! `Option` begins with `N` or `S`, a `Result` with `E` or `O` (the error
//! itself is not written), a list with `[` and its length. `P` is a panic.
//!
//! A function whose types are not among these is listed and left to be
//! written by hand in both programs.

use crate::extract::{Extract, PubFn};
use std::fmt::Write;
use syn::{GenericArgument, PathArguments, Type};

/// What an argument or a result is, as far as it can be read and written.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Kind {
    Unit,
    Text,
    Bytes,
    Char,
    Bool,
    Int(String),
    Option(Box<Kind>),
    Result(Box<Kind>),
    List(Box<Kind>),
}

/// A parameter: what it is, and whether the origin takes it by reference.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Param {
    kind: Kind,
    by_ref: bool,
}

/// The files of the comparison, and the functions left to be written.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Reference {
    pub cargo_toml: String,
    pub main_rs: String,
    pub driver_bmb: String,
    pub functions_json: String,
    pub served: usize,
    pub left: Vec<String>,
}

fn int(name: &str) -> bool {
    matches!(
        name,
        "u8" | "u16" | "u32" | "u64" | "usize" | "i8" | "i16" | "i32" | "i64" | "isize"
    )
}

/// The crate's own names for types, without parameters.
type Names = std::collections::BTreeMap<String, Type>;

fn names(sources: &[&str]) -> Names {
    let files = sources.iter().filter_map(|s| syn::parse_file(s).ok());
    files
        .flat_map(|f| f.items)
        .filter_map(|i| match i {
            syn::Item::Type(t) if t.generics.params.is_empty() => {
                Some((t.ident.to_string(), *t.ty))
            }
            _ => None,
        })
        .collect()
}

fn kind(t: &Type, own: &Names) -> Option<Kind> {
    match t {
        Type::Tuple(x) if x.elems.is_empty() => Some(Kind::Unit),
        Type::Reference(r) if r.mutability.is_none() => kind(&r.elem, own),
        Type::Slice(s) => match kind(&s.elem, own)? {
            Kind::Int(n) if n == "u8" => Some(Kind::Bytes),
            k => Some(Kind::List(Box::new(k))),
        },
        Type::Array(a) => match kind(&a.elem, own)? {
            Kind::Int(n) if n == "u8" => Some(Kind::Bytes),
            _ => None,
        },
        Type::Path(p) if p.qself.is_none() => {
            let last = p.path.segments.last()?;
            let name = last.ident.to_string();
            let mut inner = match &last.arguments {
                PathArguments::AngleBracketed(a) => a
                    .args
                    .iter()
                    .filter_map(|g| match g {
                        GenericArgument::Type(t) => Some(t),
                        _ => None,
                    })
                    .collect(),
                _ => Vec::new(),
            }
            .into_iter();
            match (name.as_str(), inner.next()) {
                ("str" | "String", None) => Some(Kind::Text),
                ("char", None) => Some(Kind::Char),
                ("bool", None) => Some(Kind::Bool),
                (n, None) if int(n) => Some(Kind::Int(name)),
                ("Cow", Some(t)) => kind(t, own),
                ("Option", Some(t)) => Some(Kind::Option(Box::new(kind(t, own)?))),
                ("Result", Some(t)) => Some(Kind::Result(Box::new(kind(t, own)?))),
                ("Vec", Some(t)) => match kind(t, own)? {
                    Kind::Int(n) if n == "u8" => Some(Kind::Bytes),
                    k => Some(Kind::List(Box::new(k))),
                },
                // A name for itself is not looked up again.
                (n, None) => {
                    let mut rest = own.clone();
                    kind(&rest.remove(n)?, &rest)
                }
                _ => None,
            }
        }
        _ => None,
    }
}

/// The kind of a parameter: a plain value, text or bytes, or a type bounded
/// by `AsRef<str>` or `AsRef<[u8]>`.
fn param(f: &PubFn, text: &str, own: &Names) -> Option<Param> {
    let flat = |s: &str| s.replace(' ', "");
    let (t, sig) = (flat(text), flat(&f.signature));
    let bound = |what: &str| {
        t == format!("implAsRef<{what}>")
            || sig.contains(&format!("{t}:AsRef<{what}>"))
            || sig.contains(&format!("{t}:?Sized+AsRef<{what}>"))
    };
    if bound("str") {
        return Some(Param {
            kind: Kind::Text,
            by_ref: true,
        });
    }
    if bound("[u8]") {
        return Some(Param {
            kind: Kind::Bytes,
            by_ref: true,
        });
    }
    let ty: Type = syn::parse_str(text).ok()?;
    if matches!(ty, Type::Array(_))
        || matches!(&ty, Type::Reference(r) if matches!(*r.elem, Type::Array(_)))
    {
        return None;
    }
    let k = kind(&ty, own)?;
    if matches!(
        k,
        Kind::Unit | Kind::Option(_) | Kind::Result(_) | Kind::List(_)
    ) {
        return None;
    }
    Some(Param {
        by_ref: matches!(ty, Type::Reference(_)),
        kind: k,
    })
}

fn served(f: &PubFn, own: &Names) -> Option<(Vec<Param>, Kind)> {
    let ps = f
        .params
        .iter()
        .map(|(_, t)| param(f, t, own))
        .collect::<Option<Vec<_>>>()?;
    if f.params.iter().any(|(n, _)| n == "self") || f.signature.contains("unsafe fn") {
        return None;
    }
    Some((ps, kind(&syn::parse_str(&f.returns).ok()?, own)?))
}

/// `src/a/b.rs` is the module `a::b`, `lib.rs` the crate itself.
fn module(file: &str) -> String {
    let inside = file.rsplit_once("src/").map_or(file, |x| x.1);
    let stem = inside.trim_end_matches(".rs").trim_end_matches("/mod");
    if matches!(stem, "lib" | "main" | "mod") {
        String::new()
    } else {
        format!("{}::", stem.replace('/', "::"))
    }
}

fn rust_value(k: &Kind, x: &str, n: &mut usize) -> String {
    *n += 1;
    let v = format!("v{n}");
    match k {
        Kind::Unit => format!("let () = {x};"),
        Kind::Text => format!("put(o, str::as_bytes(AsRef::<str>::as_ref(&{x})));"),
        Kind::Bytes => format!("put(o, AsRef::<[u8]>::as_ref(&{x}));"),
        Kind::Char => format!("o.extend(format!(\"{{}};\", {x} as u32).bytes());"),
        Kind::Bool => format!("o.push(if {x} {{ b'T' }} else {{ b'F' }});"),
        Kind::Int(_) => format!("o.extend(format!(\"{{}};\", {x}).bytes());"),
        Kind::Option(k) => format!(
            "match {x} {{ None => o.push(b'N'), Some({v}) => {{ o.push(b'S'); {} }} }}",
            rust_value(k, &v, n)
        ),
        Kind::Result(k) => format!(
            "match {x} {{ Err(_) => o.push(b'E'), Ok({v}) => {{ o.push(b'O'); {} }} }}",
            rust_value(k, &v, n)
        ),
        Kind::List(k) => format!(
            "{{ let l = {x}; o.extend(format!(\"[{{}};\", l.len()).bytes()); for {v} in l {{ {} }} }}",
            rust_value(k, &v, n)
        ),
    }
}

fn bmb_type(k: &Kind) -> String {
    match k {
        Kind::Unit => "()".into(),
        Kind::Text => "String".into(),
        Kind::Bytes => "Vec<u8>".into(),
        Kind::Char => "char".into(),
        Kind::Bool => "bool".into(),
        Kind::Int(n) => n.clone(),
        Kind::Option(k) => format!("Option<{}>", bmb_type(k)),
        Kind::Result(k) => format!("Result<{}, TODO>", bmb_type(k)),
        Kind::List(k) => format!("Vec<{}>", bmb_type(k)),
    }
}

/// Writes the value `x`; a call is bound to a name first unless a `match` takes it.
fn bmb_value(k: &Kind, x: &str, call: bool, n: &mut usize) -> String {
    *n += 1;
    let v = format!("v{n}");
    if call && !matches!(k, Kind::Option(_) | Kind::Result(_)) {
        return format!(
            "let {v}: {} = {x}; {}",
            bmb_type(k),
            bmb_value(k, &v, false, n)
        );
    }
    match k {
        Kind::Unit => String::new(),
        Kind::Text => format!("put(o, {x}.as_bytes());"),
        Kind::Bytes => format!("put(o, {x}.as_slice());"),
        Kind::Char => format!("number(o, u32::from({x}) as i64);"),
        Kind::Bool => format!("if {x} {{ o.push(b'T'); }} else {{ o.push(b'F'); }}"),
        Kind::Int(t) if t == "u64" || t == "usize" => format!("natural(o, {x} as u64);"),
        Kind::Int(_) => format!("number(o, {x} as i64);"),
        Kind::Option(k) => format!(
            "match {x} {{ None => {{ o.push(b'N'); }}, Some({v}) => {{ o.push(b'S'); {} }}, }}",
            bmb_value(k, &v, false, n)
        ),
        Kind::Result(k) => format!(
            "match {x} {{ Ok({v}) => {{ o.push(b'O'); {} }}, Err(e{v}) => {{ o.push(b'E'); }}, }}",
            bmb_value(k, &v, false, n)
        ),
        Kind::List(k) => format!(
            "o.push(b'['); natural(o, {x}.len() as u64); for i{v} in 0..{x}.len() {{ {} }}",
            bmb_value(k, &format!("{x}[i{v}]"), false, n)
        ),
    }
}

fn name_of(k: &Kind) -> String {
    match k {
        Kind::Text => "text".into(),
        Kind::Bytes => "bytes".into(),
        Kind::Char => "char".into(),
        Kind::Bool => "bool".into(),
        Kind::Int(n) => n.clone(),
        _ => unreachable!("not a parameter"),
    }
}

const RUST_HEAD: &str = r#"//! Asks the origin. Written by `rust2bmb --reference`: a function it could not serve is named below and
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
"#;

const BMB_HEAD: &str = r#"#[summary("Asks the port what `tests/reference` asks the origin: a function and its arguments, each ended by a byte 31, up to a byte 30. The answer is its length and its bytes")]
mod driver {
    #[effects(alloc)]
    fn put(o: &mut Vec<u8>, s: &[u8]) -> () {
        let mut n: String = String::new();
        std::num::push_u64(&mut n, s.len() as u64);
        n.push_str("\n");
        o.extend_from_slice(n.as_bytes());
        o.extend_from_slice(s);
    }

    #[effects(alloc)]
    fn number(o: &mut Vec<u8>, x: i64) -> () {
        let mut n: String = String::new();
        std::num::push_i64(&mut n, x);
        n.push_str(";");
        o.extend_from_slice(n.as_bytes());
    }

    #[effects(alloc)]
    fn natural(o: &mut Vec<u8>, x: u64) -> () {
        let mut n: String = String::new();
        std::num::push_u64(&mut n, x);
        n.push_str(";");
        o.extend_from_slice(n.as_bytes());
    }

    #[summary("The k-th part of a question, up to 2^20 bytes of it, so that what a port requires of a length holds")]
    #[effects(alloc)]
    fn part(q: &[u8], k: usize) -> (r: Vec<u8>)
        ensures r.len() <= 1048576,
    {
        let mut p: Vec<u8> = Vec::new();
        let mut n: usize = 0;
        for i in 0..q.len()
            invariant n <= i, p.len() <= 1048576,
        {
            if q[i] == 31 {
                n = n + 1;
            } else if n == k && p.len() < 1048576 {
                p.push(q[i]);
            }
        }
        p
    }

    #[effects(alloc)]
    fn text(q: &[u8], k: usize) -> (r: String)
        ensures r.len() <= 1048576,
    {
        let p: Vec<u8> = part(q, k);
        let t: String = std::utf8::from_utf8_lossy(p.as_slice());
        if t.len() > 1048576 {
            return String::new();
        }
        t
    }

    #[effects(alloc)]
    fn given(q: &[u8], k: usize) -> i64 {
        let p: Vec<u8> = part(q, k);
        match std::num::parse_i64_bytes(p.as_slice()) {
            None => 0,
            Some(x) => x,
        }
    }

    #[effects(alloc)]
    fn given_in(q: &[u8], k: usize, lo: i64, hi: i64) -> (r: i64)
        requires lo <= 0, 0 <= hi,
        ensures lo <= r, r <= hi,
    {
        let x: i64 = given(q, k);
        if lo <= x && x <= hi {
            return x;
        }
        0
    }

    #[effects(alloc)]
    fn given_natural(q: &[u8], k: usize) -> u64 {
        let p: Vec<u8> = part(q, k);
        match std::num::parse_u64_bytes(p.as_slice()) {
            None => 0,
            Some(x) => x,
        }
    }

    #[effects(alloc)]
    fn given_char(q: &[u8], k: usize) -> char {
        let x: u64 = given_natural(q, k);
        if x > 1114111 {
            return 'a';
        }
        match char::from_u32(x as u32) {
            None => 'a',
            Some(c) => c,
        }
    }

    #[effects(alloc, io)]
    fn answer(q: &[u8]) -> () {
        let mut b: Vec<u8> = Vec::new();
        ask(q, &mut b);
        let mut n: String = String::new();
        std::num::push_u64(&mut n, b.len() as u64);
        n.push_str("\n");
        print_str(n.as_str());
        print_bytes(b.as_slice());
    }

    #[effects(alloc, io, nondet)]
    fn main() -> () {
        let mut s: Vec<u8> = Vec::new();
        match std::io::read_to_end(&mut s) {
            Ok(n) => {},
            Err(e) => { std::process::exit(2); },
        }
        let mut a: usize = 0;
        for i in 0..s.len()
            invariant a <= i,
        {
            if s[i] == 30 {
                answer(&s[a..i]);
                a = i + 1;
            }
        }
    }

"#;

/// The string literals of a file, those inside macro calls too, but for its documentation.
fn strings(source: &str) -> Vec<String> {
    fn walk(t: proc_macro2::TokenStream, v: &mut Vec<String>) {
        let mut attribute = false;
        for x in t {
            match x {
                proc_macro2::TokenTree::Group(g) if !attribute => walk(g.stream(), v),
                proc_macro2::TokenTree::Literal(l) => match syn::parse_str(&l.to_string()) {
                    Ok(syn::Lit::Str(s)) => v.push(s.value()),
                    Ok(syn::Lit::ByteStr(b)) => v.extend(String::from_utf8(b.value())),
                    _ => {}
                },
                proc_macro2::TokenTree::Punct(p) if matches!(p.as_char(), '#' | '!') => {
                    attribute = p.as_char() == '#' || attribute;
                    continue;
                }
                _ => {}
            }
            attribute = false;
        }
    }
    let mut v = Vec::new();
    if let Ok(t) = source.parse() {
        walk(t, &mut v);
    }
    v
}

/// The parameter types and the result type of `name` in the text of the port,
/// which is in normal form: a declaration is one line.
fn port_fn<'a>(port: &'a str, name: &str) -> Option<(Vec<&'a str>, &'a str)> {
    let head = format!("    fn {name}(");
    let line = port.lines().find_map(|l| l.strip_prefix(head.as_str()))?;
    let (params, ret) = line.split_once(") -> ")?;
    let types = params
        .split(", ")
        .filter_map(|p| Some(p.split_once(": ")?.1))
        .collect();
    let named = ret
        .strip_prefix("(r: ")
        .and_then(|t| t.trim_end().strip_suffix(')'));
    Some((types, named.unwrap_or(ret.trim_end_matches(" {"))))
}

/// The kind `k` where the port declares `t`: it may give bytes for text.
fn declared(k: &Kind, t: &str) -> Kind {
    let inner = t
        .split_once('<')
        .map_or("", |(_, x)| &x[..x.len().saturating_sub(1)]);
    match k {
        Kind::Text if t == "Vec<u8>" => Kind::Bytes,
        Kind::Option(x) => Kind::Option(Box::new(declared(
            x,
            inner.split(", ").next().unwrap_or(""),
        ))),
        Kind::Result(x) => Kind::Result(Box::new(declared(
            x,
            inner.split(", ").next().unwrap_or(""),
        ))),
        Kind::List(x) => Kind::List(Box::new(declared(x, inner))),
        k => k.clone(),
    }
}

/// Writes the files for the crate `name` in version `version`; the port's
/// functions are looked for in the unit `unit`. With the text of the port, a
/// function that it does not have is left out, and the calls are written for
/// the declarations it has: `&[u8]` for `&str`, `Result` for `Option`.
/// A file below `tests/` declares nothing public; its texts seed the questions.
pub fn reference(
    found: &Extract,
    sources: &[&str],
    name: &str,
    version: &str,
    unit: &str,
    port: &str,
) -> Reference {
    let own = self::names(sources);
    let krate = name.replace('-', "_");
    let mut r = Reference {
        cargo_toml: format!(
            "[package]\nname = \"reference\"\nversion = \"0.0.0\"\nedition = \"2021\"\npublish = false\n\n[dependencies]\n{name} = \"={version}\"\n\n[workspace]\n"
        ),
        main_rs: RUST_HEAD.into(),
        driver_bmb: BMB_HEAD.into(),
        ..Reference::default()
    };
    let (mut arms, mut asks, mut fns) = (String::new(), String::new(), String::new());
    let mut listed = Vec::new();
    let mut names = std::collections::BTreeSet::new();
    for f in found
        .functions
        .iter()
        .filter(|f| !f.file.contains("/tests/"))
    {
        let path = match &f.owner {
            Some(o) => format!("{o}::{}", f.name),
            None => f.name.clone(),
        };
        let path = format!("{}{path}", module(&f.file));
        let Some((ps, ret)) = served(f, &own).filter(|_| names.insert(path.clone())) else {
            r.left.push(format!("{path}: {}", f.signature));
            continue;
        };
        let in_port = port_fn(port, &f.name);
        if in_port.is_none() && !port.is_empty() {
            r.left.push(format!("{path}: not in the port"));
            continue;
        }
        let (types, gives) = in_port.unwrap_or_default();
        let (mut given, mut lets, mut passed) = (Vec::new(), String::new(), Vec::new());
        for (i, p) in ps.iter().enumerate() {
            let k = i + 1;
            let x = match &p.kind {
                Kind::Text if p.by_ref => format!("text(a[{k}])"),
                Kind::Text => format!("text(a[{k}]).to_string()"),
                Kind::Bytes if p.by_ref => format!("a[{k}]"),
                Kind::Bytes => format!("a[{k}].to_vec()"),
                Kind::Char => format!("char::from_u32(text(a[{k}]).parse().unwrap()).unwrap()"),
                Kind::Bool => format!("(a[{k}] == b\"1\")"),
                _ => format!("text(a[{k}]).parse().unwrap()"),
            };
            let value = matches!(p.kind, Kind::Text | Kind::Bytes);
            given.push(if p.by_ref && !value {
                format!("&{x}")
            } else {
                x
            });
            let (ty, read, pass) = match &p.kind {
                Kind::Text => (
                    "String".to_string(),
                    format!("text(q, {k})"),
                    if p.by_ref && types.get(i) == Some(&"&[u8]") {
                        format!("a{k}.as_bytes()")
                    } else if p.by_ref {
                        format!("a{k}.as_str()")
                    } else {
                        format!("a{k}")
                    },
                ),
                Kind::Bytes => (
                    "Vec<u8>".to_string(),
                    format!("part(q, {k})"),
                    if p.by_ref {
                        format!("a{k}.as_slice()")
                    } else {
                        format!("a{k}")
                    },
                ),
                Kind::Char => (
                    "char".to_string(),
                    format!("given_char(q, {k})"),
                    format!("a{k}"),
                ),
                Kind::Bool => (
                    "bool".to_string(),
                    format!("given(q, {k}) == 1"),
                    format!("a{k}"),
                ),
                other => {
                    let t = bmb_type(other);
                    let natural = t == "u64" || t == "usize";
                    let read = match (natural, t.as_str()) {
                        (true, "u64") => format!("given_natural(q, {k})"),
                        (true, _) => format!("given_natural(q, {k}) as usize"),
                        (false, "i64") => format!("given(q, {k})"),
                        _ => {
                            let bits: u32 = t[1..].parse().unwrap_or(8);
                            let (lo, hi) = match t.starts_with('u') {
                                true => (0, (1i64 << bits) - 1),
                                false => (-(1i64 << (bits - 1)), (1i64 << (bits - 1)) - 1),
                            };
                            format!("given_in(q, {k}, {lo}, {hi}) as {t}")
                        }
                    };
                    (t, read, format!("a{k}"))
                }
            };
            let _ = write!(lets, "let a{k}: {ty} = {read}; ");
            passed.push(pass);
        }
        let call = format!("{krate}::{path}({})", given.join(", "));
        let _ = writeln!(
            arms,
            "        \"{path}\" => {{\n            {}\n        }}",
            rust_value(&ret, &call, &mut 0)
        );
        let gives_kind = declared(&ret, gives);
        let asked = format!("{unit}::{}({})", f.name, passed.join(", "));
        let own_name = format!("ask_{}", path.replace("::", "_").to_lowercase());
        let _ = writeln!(
            asks,
            "        if f == \"{path}\" {{ {own_name}(q, o); return; }}"
        );
        let _ = writeln!(
            fns,
            "    #[effects(alloc)]\n    fn {own_name}(q: &[u8], o: &mut Vec<u8>) -> () {{\n        {lets}{}\n    }}\n",
            match &gives_kind {
                // The port says why there is no value; the question is whether.
                Kind::Option(k) if gives.starts_with("Result<") => format!(
                    "match {asked} {{ Ok(v) => {{ o.push(b'S'); {} }}, Err(e) => {{ o.push(b'N'); }}, }}",
                    bmb_value(k, "v", false, &mut 0)
                ),
                Kind::Result(k) if gives.starts_with("Option<") => format!(
                    "match {asked} {{ None => {{ o.push(b'E'); }}, Some(v) => {{ o.push(b'O'); {} }}, }}",
                    bmb_value(k, "v", false, &mut 0)
                ),
                _ => bmb_value(&gives_kind, &asked, true, &mut 0),
            }
        );
        let kinds: Vec<String> = ps
            .iter()
            .map(|p| format!("\"{}\"", name_of(&p.kind)))
            .collect();
        listed.push(format!("    [\"{path}\", [{}]]", kinds.join(", ")));
        r.served += 1;
    }
    r.main_rs.push_str(&arms);
    for l in &r.left {
        let _ = writeln!(r.main_rs, "        // by hand: {l}");
    }
    r.main_rs
        .push_str("        f => panic!(\"no function {f}\"),\n    }\n}\n");
    r.driver_bmb.push_str(&fns);
    r.driver_bmb.push_str("    #[effects(alloc)]\n    fn ask(q: &[u8], o: &mut Vec<u8>) -> () {\n        let f: String = text(q, 0);\n");
    r.driver_bmb.push_str(&asks);
    r.driver_bmb.push_str("        o.push(b'?');\n    }\n}\n");
    let mut seen = std::collections::BTreeSet::new();
    let literals: Vec<String> = sources
        .iter()
        .flat_map(|t| strings(t))
        .filter(|l| !l.is_empty() && l.len() <= 200 && seen.insert(l.clone()))
        .map(|l| format!("    {}", crate::extract::json_str(&l)))
        .collect();
    r.functions_json = format!(
        "{{\n  \"functions\": [\n{}\n  ],\n  \"seeds\": [\n{}\n  ]\n}}\n",
        listed.join(",\n"),
        literals.join(",\n")
    );
    r
}
