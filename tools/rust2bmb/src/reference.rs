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
//! A value of the crate's own type is asked for by the text it is made from: a
//! method's first argument is that text. `!` is the answer where neither side
//! makes a value of it, and a function that gives one answers only that it did.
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
    /// -1, 0 or 1.
    Order,
    /// A value of a type of the crate that a text makes.
    Made(String),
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
type Aliases = std::collections::BTreeMap<String, Type>;

/// The crate's own types: other names for types, and the ones that a text makes.
#[derive(Debug, Clone, Default)]
struct Names {
    types: Aliases,
    made: Makers,
}

/// What a text makes a value with: the call, and the text after it that leaves
/// an `Option`.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Maker {
    path: String,
    after: &'static str,
}

/// The crate's own types that a text makes.
type Makers = std::collections::BTreeMap<String, Maker>;

/// The last name of a type's path.
fn named(t: &Type) -> Option<String> {
    match t {
        Type::Path(p) => Some(p.path.segments.last()?.ident.to_string()),
        _ => None,
    }
}

/// `Parse` for `Parse<'a>`.
fn bare(owner: &str) -> &str {
    owner.split('<').next().unwrap_or(owner).trim()
}

/// Where a program outside of the crate finds its public names.
#[derive(Debug, Clone, Default)]
struct Places {
    /// The names that a `pub use` gives; taken to be at the root.
    root: std::collections::BTreeSet<String>,
    /// The modules that are public, and the ones whose names are all given.
    open: std::collections::BTreeSet<String>,
    given: std::collections::BTreeSet<String>,
    /// The module of each type.
    types: std::collections::BTreeMap<String, String>,
}

impl Places {
    fn walk(&mut self, t: &syn::UseTree, last: &str) {
        match t {
            syn::UseTree::Path(p) => self.walk(&p.tree, &p.ident.to_string()),
            syn::UseTree::Name(n) => {
                self.root.insert(n.ident.to_string());
            }
            syn::UseTree::Group(g) => g.items.iter().for_each(|t| self.walk(t, last)),
            syn::UseTree::Glob(_) => {
                self.given.insert(last.to_string());
            }
            syn::UseTree::Rename(_) => {}
        }
    }

    fn of(sources: &[(&str, &str)]) -> Places {
        let mut p = Places::default();
        for (file, text) in sources {
            let Ok(f) = syn::parse_file(text) else {
                continue;
            };
            let public = |v: &syn::Visibility| matches!(v, syn::Visibility::Public(_));
            for i in &f.items {
                let kind = match i {
                    syn::Item::Use(u) if public(&u.vis) => {
                        p.walk(&u.tree, "");
                        continue;
                    }
                    syn::Item::Mod(m) if public(&m.vis) => {
                        p.open.insert(m.ident.to_string());
                        continue;
                    }
                    syn::Item::Struct(x) => &x.ident,
                    syn::Item::Enum(x) => &x.ident,
                    _ => continue,
                };
                p.types.insert(kind.to_string(), module(file));
            }
        }
        p
    }

    /// The path of `name`, which the file declares or adds to; none when no
    /// path from outside is known.
    fn path(&self, name: &str, file: &str) -> Option<String> {
        let inside = self.types.get(name).cloned().unwrap_or(module(file));
        let parts: Vec<&str> = inside.split("::").filter(|m| !m.is_empty()).collect();
        let last = parts.last().copied().unwrap_or("");
        if self.root.contains(name) || self.given.contains(last) {
            return Some(name.to_string());
        }
        parts
            .iter()
            .all(|m| self.open.contains(*m))
            .then(|| format!("{inside}{name}"))
    }

    fn function(&self, f: &PubFn) -> Option<String> {
        match f.owner.as_deref().map(bare) {
            Some(o) => Some(format!("{}::{}", self.path(o, &f.file)?, f.name)),
            None => self.path(&f.name, &f.file),
        }
    }
}

/// The path as a program outside of the crate writes it.
fn outside(krate: &str, path: &str) -> String {
    match path.strip_suffix("::FromStr") {
        Some(t) => format!("<{krate}::{t} as std::str::FromStr>::from_str"),
        None => format!("{krate}::{path}"),
    }
}

/// A public function of one text that gives the type, or its `FromStr`.
fn makers(found: &Extract, sources: &[(&str, &str)], places: &Places) -> Makers {
    let mut m = Makers::new();
    for f in found
        .functions
        .iter()
        .filter(|f| !f.file.contains("/tests/"))
    {
        let owner = f.owner.as_deref().map_or("", bare);
        let (gives, after) = match f.returns.replace(' ', "") {
            t if t.starts_with("Result<") => (t[7..].to_string(), ".ok()"),
            t if t.starts_with("Option<") => (t[7..].to_string(), ""),
            _ => continue,
        };
        let gives = gives.split([',', '>', '<']).next().unwrap_or("");
        let gives = if gives == "Self" { owner } else { gives };
        let by_text = match f.params.as_slice() {
            [(_, t)] => matches!(t.replace(' ', "").as_str(), "&str" | "&'astr"),
            _ => false,
        };
        if !places.types.contains_key(gives) {
            continue;
        }
        if !by_text || gives.is_empty() || (!owner.is_empty() && owner != gives) {
            continue;
        }
        let Some(path) = places.function(f) else {
            continue;
        };
        m.entry(gives.to_string()).or_insert(Maker { path, after });
    }
    for (file, text) in sources {
        let Ok(f) = syn::parse_file(text) else {
            continue;
        };
        for i in &f.items {
            let syn::Item::Impl(x) = i else { continue };
            let of = x.trait_.as_ref().and_then(|t| t.1.segments.last());
            if of.is_none_or(|t| t.ident != "FromStr") {
                continue;
            }
            let Some(name) = named(&x.self_ty) else {
                continue;
            };
            let Some(path) = places.path(&name, file) else {
                continue;
            };
            let path = format!("{path}::FromStr");
            m.entry(name).or_insert(Maker {
                path,
                after: ".ok()",
            });
        }
    }
    m
}

/// The `to_string` of each type that a text makes and that the crate writes by
/// `Display`. Such a function has no line, as it is not one that the crate
/// declares.
fn written(sources: &[(&str, &str)], places: &Places, made: &Makers) -> Vec<PubFn> {
    let mut all = Vec::new();
    for (file, text) in sources {
        let Ok(f) = syn::parse_file(text) else {
            continue;
        };
        for i in &f.items {
            let syn::Item::Impl(x) = i else { continue };
            let of = x.trait_.as_ref().and_then(|t| t.1.segments.last());
            if of.is_none_or(|t| t.ident != "Display") {
                continue;
            }
            let Some(name) = named(&x.self_ty).filter(|n| made.contains_key(n)) else {
                continue;
            };
            let Some(path) = places.path(&name, file) else {
                continue;
            };
            all.push(PubFn {
                file: file.to_string(),
                line: 0,
                owner: Some(path),
                name: "to_string".into(),
                signature: String::new(),
                params: vec![("self".into(), format!("&{name}"))],
                returns: "String".into(),
                summary: None,
            });
        }
    }
    all
}

fn aliases(sources: &[(&str, &str)]) -> Aliases {
    let files = sources.iter().filter_map(|s| syn::parse_file(s.1).ok());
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
                ("Ordering", None) => Some(Kind::Order),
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
                    match rest.types.remove(n) {
                        Some(t) => kind(&t, &rest),
                        None => own.made.contains_key(n).then_some(Kind::Made(name)),
                    }
                }
                (n, Some(_)) if own.made.contains_key(n) => Some(Kind::Made(name)),
                _ => None,
            }
        }
        _ => None,
    }
}

/// The bounds that a `&str` meets, and those that a `&[u8]` meets, without lifetimes.
const OF_TEXT: [&str; 6] = [
    "AsRef<str>",
    "Into<Cow<str>>",
    "Into<String>",
    "Into<&str>",
    "ToString",
    "Display",
];
const OF_BYTES: [&str; 4] = [
    "AsRef<[u8]>",
    "Into<Cow<[u8]>>",
    "Into<Vec<u8>>",
    "Into<&[u8]>",
];

/// The text without blanks and lifetimes: `Into<Cow<'a, str>>` is `Into<Cow<str>>`.
fn flat(s: &str) -> String {
    let mut out = String::new();
    let mut left = s;
    while let Some((before, behind)) = left.split_once('\'') {
        out.push_str(before);
        let behind = behind.trim_start_matches(|c: char| c.is_alphanumeric() || c == '_');
        left = behind.trim_start().trim_start_matches(',');
    }
    out.push_str(left);
    out.replace(' ', "")
}

/// The kind of a parameter: a plain value, text or bytes, or a type with one
/// bound that text or bytes meet.
fn param(f: &PubFn, text: &str, own: &Names) -> Option<Param> {
    let (t, sig) = (flat(text), flat(&f.signature));
    let bound = |what: &&str| {
        let ends = |head: String| {
            let mut found = sig.match_indices(&head);
            found.any(|(i, _)| {
                let behind = &sig[i + head.len()..];
                behind.is_empty() || behind.starts_with([',', '>'])
            })
        };
        t == format!("impl{what}")
            || [",", "<", "where"]
                .iter()
                .any(|b| ends(format!("{b}{t}:{what}")) || ends(format!("{b}{t}:?Sized+{what}")))
    };
    if OF_TEXT.iter().any(bound) {
        return Some(Param {
            kind: Kind::Text,
            by_ref: true,
        });
    }
    if OF_BYTES.iter().any(bound) {
        return Some(Param {
            kind: Kind::Bytes,
            by_ref: true,
        });
    }
    let ty: Type = syn::parse_str(text).ok()?;
    let inner = match &ty {
        Type::Reference(r) => &*r.elem,
        t => t,
    };
    let meant = named(inner).and_then(|n| own.types.get(&n));
    if matches!(meant.unwrap_or(inner), Type::Array(_)) {
        return None;
    }
    let k = kind(&ty, own)?;
    if matches!(
        k,
        Kind::Unit | Kind::Option(_) | Kind::Result(_) | Kind::List(_) | Kind::Order
    ) {
        return None;
    }
    Some(Param {
        by_ref: matches!(ty, Type::Reference(_)),
        kind: k,
    })
}

fn served(f: &PubFn, own: &Names) -> Option<(Vec<Param>, Kind)> {
    if f.signature.contains("unsafe fn") {
        return None;
    }
    let owner = f.owner.as_deref().map_or("Self", bare);
    let whole = |t: &str| t.replace("Self", owner);
    let ps = f
        .params
        .iter()
        .map(|(_, t)| param(f, &whole(t), own))
        .collect::<Option<Vec<_>>>()?;
    Some((ps, kind(&syn::parse_str(&whole(&f.returns)).ok()?, own)?))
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
        Kind::Order => format!("o.extend(format!(\"{{}};\", {x} as i8).bytes());"),
        Kind::Made(_) => format!("let _ = {x};"),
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
        Kind::Int(n) | Kind::Made(n) => n.clone(),
        Kind::Order => "i8".into(),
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
        Kind::Unit | Kind::Made(_) => String::new(),
        Kind::Text => format!("put(o, {x}.as_bytes());"),
        Kind::Bytes => format!("put(o, {x}.as_slice());"),
        Kind::Char => format!("number(o, u32::from({x}) as i64);"),
        Kind::Bool => format!("if {x} {{ o.push(b'T'); }} else {{ o.push(b'F'); }}"),
        Kind::Int(t) if t == "u64" || t == "usize" => format!("natural(o, {x} as u64);"),
        Kind::Int(_) | Kind::Order => format!("number(o, {x} as i64);"),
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
        Kind::Text | Kind::Made(_) => "text".into(),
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

/// A function that the port declares.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct Declared<'a> {
    name: &'a str,
    types: Vec<&'a str>,
    gives: &'a str,
}

/// The functions in the text of the port, which is in normal form: a
/// declaration is one line.
fn port_fns(port: &str) -> Vec<Declared<'_>> {
    port.lines()
        .filter_map(|l| {
            let (name, line) = l.strip_prefix("    fn ")?.split_once('(')?;
            let (params, ret) = line.split_once(") -> ")?;
            let types = params
                .split(", ")
                .filter_map(|p| Some(p.split_once(": ")?.1))
                .collect();
            let named = ret
                .strip_prefix('(')
                .and_then(|t| t.trim_end().strip_suffix(')')?.split_once(": "));
            let gives = named.map_or(ret.trim_end_matches(" {"), |t| t.1);
            Some(Declared { name, types, gives })
        })
        .collect()
}

/// The port's function that makes a `name` from a text: by its types, and among
/// several by its name.
fn port_maker<'a>(port: &[Declared<'a>], name: &str) -> Option<Declared<'a>> {
    let makes = |d: &&Declared| {
        let whole = d
            .gives
            .strip_prefix("Result<")
            .or(d.gives.strip_prefix("Option<"));
        matches!(d.types.as_slice(), ["&[u8]"] | ["&str"])
            && whole
                .unwrap_or(d.gives)
                .strip_prefix(name)
                .is_some_and(|x| !x.starts_with(|c: char| c.is_alphanumeric() || c == '_'))
    };
    let all: Vec<&Declared> = port.iter().filter(makes).collect();
    ["parse", "new", "read", ""]
        .iter()
        .find_map(|w| all.iter().find(|d| d.name.contains(w)))
        .map(|d| (*d).clone())
}

/// The port's function for `f`: of its name, or `comparator_matches` where the
/// first argument is the `Comparator`, or what makes the value that `f` makes.
fn in_port<'a>(
    port: &[Declared<'a>],
    f: &PubFn,
    path: &str,
    ps: &[Param],
    own: &Names,
) -> Option<Declared<'a>> {
    let made = own.made.iter().find(|(_, m)| m.path == path);
    if let Some((n, _)) = made {
        return port_maker(port, n);
    }
    let Some(Param {
        kind: Kind::Made(n),
        ..
    }) = ps.first()
    else {
        let same = |d: &&Declared| d.name == f.name && d.types.len() == ps.len();
        return port.iter().find(same).cloned();
    };
    let of = |d: &&Declared| {
        d.types.len() == ps.len() && d.types[0].trim_start_matches('&') == n.as_str()
    };
    let (exact, tail) = (f.name.trim_end_matches('_'), format!("_{}", f.name));
    port.iter()
        .filter(of)
        .find(|d| d.name.trim_end_matches('_') == exact)
        .or(port.iter().filter(of).find(|d| d.name.ends_with(&tail)))
        .or_else(|| {
            // What `Display` writes has a name of the port's own.
            let text = ["String", "Vec<u8>", "Option<String>", "Option<Vec<u8>>"];
            let writes = |d: &&Declared| {
                text.contains(&d.gives)
                    && ["print", "write", "text", "format"]
                        .iter()
                        .any(|w| d.name.starts_with(w))
            };
            port.iter()
                .filter(of)
                .filter(|_| f.line == 0 && f.name == "to_string")
                .find(writes)
        })
        .cloned()
}

/// The kind `k` where the port declares `t`: it may give bytes for text.
fn declared(k: &Kind, t: &str, unit: &str) -> Kind {
    let inner = t
        .split_once('<')
        .map_or("", |(_, x)| &x[..x.len().saturating_sub(1)]);
    match k {
        Kind::Text if t == "Vec<u8>" => Kind::Bytes,
        Kind::Made(_) if !t.contains("::") => Kind::Made(format!("{unit}::{t}")),
        Kind::Made(_) => Kind::Made(t.to_string()),
        Kind::Option(x) => Kind::Option(Box::new(declared(
            x,
            inner.split(", ").next().unwrap_or(""),
            unit,
        ))),
        Kind::Result(x) => Kind::Result(Box::new(declared(
            x,
            inner.split(", ").next().unwrap_or(""),
            unit,
        ))),
        Kind::List(x) => Kind::List(Box::new(declared(x, inner, unit))),
        k => k.clone(),
    }
}

/// Writes the files for the crate `name` in version `version`; the port's
/// functions are looked for in the unit `unit`. With the text of the port, a
/// function that it does not have is left out, and the calls are written for
/// the declarations it has: `&[u8]` for `&str`, `Result` for `Option`.
/// `sources` holds the path and the text of each file.
/// A file below `tests/` declares nothing public; its texts seed the questions.
pub fn reference(
    found: &Extract,
    sources: &[(&str, &str)],
    name: &str,
    version: &str,
    unit: &str,
    port: &str,
) -> Reference {
    let (all, sources) = (
        sources,
        sources
            .iter()
            .filter(|(p, _)| !p.contains("/tests/") && !p.starts_with("tests/"))
            .copied()
            .collect::<Vec<_>>(),
    );
    let sources = sources.as_slice();
    let places = Places::of(sources);
    let own = Names {
        types: aliases(sources),
        made: makers(found, sources, &places),
    };
    let declares = port_fns(port);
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
    // A `FromStr` is a function too, where no public one makes the value.
    let by_trait: Vec<PubFn> = own
        .made
        .iter()
        .filter_map(|(n, m)| {
            let owner = m.path.strip_suffix("::FromStr")?;
            Some(PubFn {
                file: "src/lib.rs".into(),
                line: 0,
                owner: Some(owner.into()),
                name: "from_str".into(),
                signature: String::new(),
                params: vec![("s".into(), "&str".into())],
                returns: format!("Result<{n}, ()>"),
                summary: None,
            })
        })
        .collect();
    let by_display = written(sources, &places, &own.made);
    for f in found
        .functions
        .iter()
        .filter(|f| !f.file.contains("/tests/"))
        .chain(&by_trait)
        .chain(&by_display)
    {
        let by = f.owner.as_ref().filter(|_| f.line == 0);
        let path = match by {
            Some(o) if f.name == "to_string" => Some(format!("{o}::to_string")),
            Some(o) => Some(format!("{o}::FromStr")),
            None => places.function(f),
        };
        let Some(path) = path else {
            r.left.push(format!("{}: in a private module", f.name));
            continue;
        };
        let Some((ps, ret)) = served(f, &own).filter(|_| names.insert(path.clone())) else {
            r.left.push(format!("{path}: {}", f.signature));
            continue;
        };
        let in_port = in_port(&declares, f, &path, &ps, &own)
            .filter(|d| !matches!(ret, Kind::Made(_)) || !d.gives.contains('<'));
        if in_port.is_none() && !port.is_empty() {
            r.left
                .push(format!("{path}: not in the port with these arguments"));
            continue;
        }
        let called = in_port.as_ref().map_or(f.name.as_str(), |d| d.name);
        let Declared { types, gives, .. } = in_port.clone().unwrap_or_default();
        // What makes the crate's own values before the call, in both programs.
        let (mut first, mut open, mut close) = (String::new(), String::new(), String::new());
        let (mut given, mut lets, mut passed) = (Vec::new(), String::new(), Vec::new());
        for (i, p) in ps.iter().enumerate() {
            let k = i + 1;
            if let Kind::Made(n) = &p.kind {
                let m = &own.made[n];
                let path = outside(&krate, &m.path);
                let _ = write!(
                    first,
                    "let Some(m{k}) = {path}(text(a[{k}])){} else {{ o.push(b'!'); return; }};\n            ",
                    m.after
                );
                given.push(format!("{}m{k}", if p.by_ref { "&" } else { "" }));
                let by = port_maker(&declares, n).unwrap_or(Declared {
                    name: "TODO",
                    types: vec!["&[u8]"],
                    gives: "Result<",
                });
                let _ = write!(lets, "let a{k}: String = text(q, {k}); ");
                let take = if by.types == ["&str"] {
                    "as_str"
                } else {
                    "as_bytes"
                };
                let made = format!("{unit}::{}(a{k}.{take}())", by.name);
                let (o, c) = if by.gives.starts_with("Result<") {
                    (
                        format!("match {made} {{ Ok(m{k}) => {{ "),
                        format!(" }}, Err(e{k}) => {{ o.push(b'!'); }}, }}"),
                    )
                } else if by.gives.starts_with("Option<") {
                    (
                        format!("match {made} {{ None => {{ o.push(b'!'); }}, Some(m{k}) => {{ "),
                        " }, }".to_string(),
                    )
                } else {
                    (
                        format!("let m{k}: {unit}::{} = {made}; ", by.gives),
                        String::new(),
                    )
                };
                open.push_str(&o);
                close.insert_str(0, &c);
                let by_ref = types.get(i).map_or(p.by_ref, |t| t.starts_with('&'));
                passed.push(format!("{}m{k}", if by_ref { "&" } else { "" }));
                continue;
            }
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
        let call = format!("{}({})", outside(&krate, &path), given.join(", "));
        let _ = writeln!(
            arms,
            "        \"{path}\" => {{\n            {first}{}\n        }}",
            rust_value(&ret, &call, &mut 0)
        );
        // A text of the crate that the port may not have.
        let may = gives
            .strip_prefix("Option<")
            .and_then(|t| t.strip_suffix('>'))
            .filter(|_| matches!(ret, Kind::Text));
        let gives_kind = declared(&ret, may.unwrap_or(gives), unit);
        let asked = format!("{unit}::{called}({})", passed.join(", "));
        let own_name = format!("ask_{}", path.replace("::", "_").to_lowercase());
        let _ = writeln!(
            asks,
            "        if f == \"{path}\" {{ {own_name}(q, o); return; }}"
        );
        let _ = writeln!(
            fns,
            "    #[effects(alloc)]\n    fn {own_name}(q: &[u8], o: &mut Vec<u8>) -> () {{\n        {lets}{open}{}{close}\n    }}\n",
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
                k if may.is_some() => format!(
                    "match {asked} {{ None => {{ o.push(b'!'); }}, Some(v) => {{ {} }}, }}",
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
    let literals: Vec<String> = all
        .iter()
        .flat_map(|t| strings(t.1))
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
