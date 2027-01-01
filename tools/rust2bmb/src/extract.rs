//! What a port starts from, read off the origin's source: the public
//! functions with their signatures, and the test functions with what they
//! assert. Nothing is rewritten here. The body of a port is written by a
//! person or an agent together with its contracts; this gives the list of
//! what to write and the cases the origin already states.
//!
//! Syntax only. A function is public when it is written `pub` (a free
//! function, or a member of an inherent impl) or is a member of a `pub`
//! trait, outside any private inline module. Whether the crate re-exports it
//! is not judged. A test is a function with `#[test]` or `#[rstest]`, wherever it
//! is; the rows of a table test (`#[case(..)]`) are its cases. An
//! assertion is a call of a macro or a function whose name starts with
//! `assert`: the origin's own helpers (`assert_to_string(..)`) count, since
//! they are how its tests state their cases.

use quote::ToTokens;
use syn::visit::Visit;
use syn::{Attribute, Expr, FnArg, ImplItem, Item, ReturnType, Signature, TraitItem, Visibility};

/// A public function of the origin.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PubFn {
    pub file: String,
    pub line: usize,
    /// The type or trait it is a member of.
    pub owner: Option<String>,
    pub name: String,
    /// The signature as source text, without the body.
    pub signature: String,
    /// `(name, type)`; a receiver is `("self", "&Self")` and the like.
    pub params: Vec<(String, String)>,
    /// The return type; `()` when none is written.
    pub returns: String,
    /// The first paragraph of its `///` comment.
    pub summary: Option<String>,
}

/// One assertion of a test.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Assertion {
    pub line: usize,
    /// `assert_eq`, `assert`, or the origin's helper.
    pub name: String,
    /// The arguments as source text.
    pub args: Vec<String>,
    /// The string and byte-string literals in the arguments, in order.
    pub literals: Vec<String>,
}

/// A test function of the origin.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TestFn {
    pub file: String,
    pub line: usize,
    pub name: String,
    pub should_panic: bool,
    /// The arguments of each `#[case(..)]` above it, as source text.
    pub cases: Vec<Vec<String>>,
    pub assertions: Vec<Assertion>,
}

/// What `extract` found in the files given.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Extract {
    pub functions: Vec<PubFn>,
    pub tests: Vec<TestFn>,
}

/// Reads the files (`(path, source)`) and lists their public functions and
/// tests, in the order of the files and of the source.
pub fn extract(inputs: &[(&str, &str)]) -> Result<Extract, (usize, syn::Error)> {
    let mut out = Extract::default();
    for (k, (path, src)) in inputs.iter().enumerate() {
        let file = syn::parse_file(src).map_err(|e| (k, e))?;
        items(&file.items, path, true, &mut out);
    }
    Ok(out)
}

fn has_attr(attrs: &[Attribute], name: &str) -> bool {
    attrs.iter().any(|a| a.path().is_ident(name))
}

fn is_test(attrs: &[Attribute]) -> bool {
    has_attr(attrs, "test") || has_attr(attrs, "rstest")
}

/// The rows of a table test: the arguments of `#[case(..)]` and
/// `#[case::name(..)]`.
fn cases(attrs: &[Attribute]) -> Vec<Vec<String>> {
    attrs
        .iter()
        .filter(|a| a.path().segments[0].ident == "case")
        .filter_map(|a| {
            a.parse_args_with(syn::punctuated::Punctuated::<Expr, syn::Token![,]>::parse_terminated)
                .ok()
        })
        .map(|args| args.iter().map(text).collect())
        .collect()
}

fn is_pub(v: &Visibility) -> bool {
    matches!(v, Visibility::Public(_))
}

fn items(list: &[Item], file: &str, public: bool, out: &mut Extract) {
    for item in list {
        match item {
            Item::Fn(f) => {
                if is_test(&f.attrs) {
                    out.tests.push(test_fn(file, &f.attrs, &f.sig, &f.block));
                } else if public && is_pub(&f.vis) {
                    out.functions.push(pub_fn(file, None, &f.attrs, &f.sig));
                }
            }
            Item::Impl(i) if i.trait_.is_none() => {
                let owner = text(&i.self_ty);
                for m in &i.items {
                    if let ImplItem::Fn(f) = m {
                        if is_test(&f.attrs) {
                            out.tests.push(test_fn(file, &f.attrs, &f.sig, &f.block));
                        } else if public && is_pub(&f.vis) {
                            out.functions
                                .push(pub_fn(file, Some(owner.clone()), &f.attrs, &f.sig));
                        }
                    }
                }
            }
            Item::Trait(t) if public && is_pub(&t.vis) => {
                for m in &t.items {
                    if let TraitItem::Fn(f) = m {
                        out.functions.push(pub_fn(
                            file,
                            Some(t.ident.to_string()),
                            &f.attrs,
                            &f.sig,
                        ));
                    }
                }
            }
            Item::Mod(m) => {
                if let Some((_, inner)) = &m.content {
                    items(inner, file, public && is_pub(&m.vis), out);
                }
            }
            _ => {}
        }
    }
}

/// Source text of a piece of syntax, with the spaces a token stream puts
/// around punctuation taken out again.
fn text<T: ToTokens>(t: &T) -> String {
    let raw = t.to_token_stream().to_string();
    let mut out = String::with_capacity(raw.len());
    let chars: Vec<char> = raw.chars().collect();
    let mut in_str = false;
    let mut k = 0;
    while k < chars.len() {
        let c = chars[k];
        if in_str {
            out.push(c);
            if c == '\\' && k + 1 < chars.len() {
                out.push(chars[k + 1]);
                k += 1;
            } else if c == '"' {
                in_str = false;
            }
        } else if c == '"' {
            in_str = true;
            out.push(c);
        } else if c == ' ' {
            let prev = out.chars().last();
            let next = chars.get(k + 1).copied();
            let tight_after = matches!(prev, Some('(' | '[' | '&' | '!' | '.' | '<' | ':' | '\''));
            let tight_before = matches!(
                next,
                Some(')' | ']' | ',' | '.' | ';' | '?' | '>' | '(' | '[' | '!' | ':' | '<')
            );
            // `a : T` reads `a: T`; `-> T` and `=` keep their spaces.
            let colon_then_type = prev == Some(':') && !out.ends_with("::");
            let arrow = out.ends_with("->") || out.ends_with("=>");
            let arrow_next = next == Some('-') || next == Some('=');
            if arrow || arrow_next || colon_then_type || !(tight_after || tight_before) {
                out.push(' ');
            }
        } else {
            out.push(c);
        }
        k += 1;
    }
    out
}

fn summary(attrs: &[Attribute]) -> Option<String> {
    let mut lines = Vec::new();
    for a in attrs {
        if !a.path().is_ident("doc") {
            continue;
        }
        if let syn::Meta::NameValue(nv) = &a.meta {
            if let Expr::Lit(syn::ExprLit {
                lit: syn::Lit::Str(s),
                ..
            }) = &nv.value
            {
                let line = s.value().trim().to_string();
                if line.is_empty() {
                    if !lines.is_empty() {
                        break;
                    }
                } else {
                    lines.push(line);
                }
            }
        }
    }
    if lines.is_empty() {
        None
    } else {
        Some(lines.join(" "))
    }
}

fn pub_fn(file: &str, owner: Option<String>, attrs: &[Attribute], sig: &Signature) -> PubFn {
    let params = sig
        .inputs
        .iter()
        .map(|a| match a {
            FnArg::Receiver(r) => ("self".to_string(), text(&r.ty)),
            FnArg::Typed(t) => (text(&t.pat), text(&t.ty)),
        })
        .collect();
    let returns = match &sig.output {
        ReturnType::Default => "()".to_string(),
        ReturnType::Type(_, t) => text(t),
    };
    PubFn {
        file: file.to_string(),
        line: sig.ident.span().start().line,
        owner,
        name: sig.ident.to_string(),
        signature: text(sig),
        params,
        returns,
        summary: summary(attrs),
    }
}

struct Asserts {
    found: Vec<Assertion>,
}

fn literals(args: &[Expr]) -> Vec<String> {
    struct Lits(Vec<String>);
    impl<'ast> Visit<'ast> for Lits {
        fn visit_lit(&mut self, l: &'ast syn::Lit) {
            match l {
                syn::Lit::Str(s) => self.0.push(s.value()),
                syn::Lit::ByteStr(b) => self
                    .0
                    .push(b.value().iter().map(|&c| escape_byte(c)).collect()),
                _ => {}
            }
        }
    }
    let mut v = Lits(Vec::new());
    for a in args {
        v.visit_expr(a);
    }
    v.0
}

fn escape_byte(c: u8) -> String {
    if (0x20..0x7f).contains(&c) && c != b'\\' {
        (c as char).to_string()
    } else {
        format!("\\x{c:02x}")
    }
}

impl Asserts {
    fn push(&mut self, line: usize, name: String, args: Vec<Expr>) {
        self.found.push(Assertion {
            line,
            name,
            literals: literals(&args),
            args: args.iter().map(text).collect(),
        });
    }
}

impl<'ast> Visit<'ast> for Asserts {
    fn visit_macro(&mut self, m: &'ast syn::Macro) {
        if let Some(name) = m.path.segments.last().map(|s| s.ident.to_string()) {
            if name.starts_with("assert") || name.starts_with("debug_assert") {
                let args = m
                    .parse_body_with(
                        syn::punctuated::Punctuated::<Expr, syn::Token![,]>::parse_terminated,
                    )
                    .map(|p| p.into_iter().collect::<Vec<_>>())
                    .unwrap_or_default();
                // An assertion inside an assertion's argument is still one.
                for a in &args {
                    self.visit_expr(a);
                }
                self.push(m.path.segments[0].ident.span().start().line, name, args);
            }
        }
    }

    fn visit_expr_call(&mut self, c: &'ast syn::ExprCall) {
        if let Expr::Path(p) = &*c.func {
            if let Some(name) = p.path.segments.last().map(|s| s.ident.to_string()) {
                if name.starts_with("assert") {
                    self.push(
                        p.path.segments[0].ident.span().start().line,
                        name,
                        c.args.iter().cloned().collect(),
                    );
                }
            }
        }
        syn::visit::visit_expr_call(self, c);
    }
}

fn test_fn(file: &str, attrs: &[Attribute], sig: &Signature, block: &syn::Block) -> TestFn {
    let mut v = Asserts { found: Vec::new() };
    v.visit_block(block);
    v.found.sort_by_key(|a| a.line);
    TestFn {
        file: file.to_string(),
        line: sig.ident.span().start().line,
        name: sig.ident.to_string(),
        should_panic: has_attr(attrs, "should_panic"),
        cases: cases(attrs),
        assertions: v.found,
    }
}

pub(crate) fn json_str(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn json_list(items: &[String]) -> String {
    let parts: Vec<String> = items.iter().map(|s| json_str(s)).collect();
    format!("[{}]", parts.join(", "))
}

impl Extract {
    /// One JSON document: `{"functions": [..], "tests": [..]}`, one function
    /// or test a line.
    pub fn json(&self) -> String {
        let mut out = String::from("{\n  \"functions\": [\n");
        for (k, f) in self.functions.iter().enumerate() {
            let params: Vec<String> = f
                .params
                .iter()
                .map(|(n, t)| format!("[{}, {}]", json_str(n), json_str(t)))
                .collect();
            out.push_str(&format!(
                "    {{\"file\": {}, \"line\": {}, \"owner\": {}, \"name\": {}, \"signature\": {}, \"params\": [{}], \"returns\": {}, \"summary\": {}}}{}\n",
                json_str(&f.file),
                f.line,
                f.owner.as_deref().map_or("null".to_string(), json_str),
                json_str(&f.name),
                json_str(&f.signature),
                params.join(", "),
                json_str(&f.returns),
                f.summary.as_deref().map_or("null".to_string(), json_str),
                if k + 1 < self.functions.len() { "," } else { "" }
            ));
        }
        out.push_str("  ],\n  \"tests\": [\n");
        for (k, t) in self.tests.iter().enumerate() {
            let asserts: Vec<String> = t
                .assertions
                .iter()
                .map(|a| {
                    format!(
                        "{{\"line\": {}, \"name\": {}, \"args\": {}, \"literals\": {}}}",
                        a.line,
                        json_str(&a.name),
                        json_list(&a.args),
                        json_list(&a.literals)
                    )
                })
                .collect();
            let rows: Vec<String> = t.cases.iter().map(|c| json_list(c)).collect();
            out.push_str(&format!(
                "    {{\"file\": {}, \"line\": {}, \"name\": {}, \"should_panic\": {}, \"cases\": [{}], \"assertions\": [{}]}}{}\n",
                json_str(&t.file),
                t.line,
                json_str(&t.name),
                t.should_panic,
                rows.join(", "),
                asserts.join(", "),
                if k + 1 < self.tests.len() { "," } else { "" }
            ));
        }
        out.push_str("  ]\n}\n");
        out
    }

    /// The skeleton of a case file in gotgan's format: every line a comment.
    /// Per file a heading, per test its name, per assertion its text. Whoever
    /// writes the driver turns each assertion into `ARGS|STDIN|STDOUT`.
    pub fn cases_skeleton(&self) -> String {
        let mut out = String::from(
            "# Cases the original crate's tests state, as comments. One case per line once\n\
             # written: ARGS|STDIN|STDOUT. Each `#   assert..` line below is one assertion of\n\
             # the origin, to be turned into a case of tests/driver.bmb or dropped with a reason.\n\
             # The `#     case(..)` lines under it are the rows of a table test: one case each.\n",
        );
        let mut file = "";
        for t in &self.tests {
            if t.file != file {
                file = &t.file;
                out.push_str(&format!("\n# ---- {file} ----\n"));
            }
            out.push_str(&format!(
                "\n# {}{}\n",
                t.name,
                if t.should_panic {
                    " (should panic)"
                } else {
                    ""
                }
            ));
            for a in &t.assertions {
                let call = if a.name.starts_with("assert_")
                    && !matches!(a.name.as_str(), "assert_eq" | "assert_ne")
                {
                    format!("{}({})", a.name, a.args.join(", "))
                } else {
                    format!("{}!({})", a.name, a.args.join(", "))
                };
                out.push_str(&format!("#   {}\n", call.replace('\n', " ")));
            }
            for c in &t.cases {
                let row = c.join(", ").replace('\n', " ");
                out.push_str(&format!("#     case({row})\n"));
            }
        }
        out
    }
}
