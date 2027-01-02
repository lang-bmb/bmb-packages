use rust2bmb::{convert, convert_all};

fn kinds(src: &str) -> Vec<&'static str> {
    convert(src, "u")
        .unwrap()
        .findings
        .iter()
        .map(|f| f.kind)
        .collect()
}

#[test]
fn wraps_in_a_unit_and_strips_what_bmb_does_not_have() {
    let out = convert("#[inline]\n#[must_use]\npub fn f(x: u8) { }\n", "u").unwrap();
    assert!(
        out.text.starts_with("#[summary(\"TODO\")]\nmod u {"),
        "{}",
        out.text
    );
    assert!(out.text.contains("#[effects(TODO)]"), "{}", out.text);
    assert!(out.text.contains("fn f(x: u8) -> ()"), "{}", out.text);
    assert!(!out.text.contains("pub "), "{}", out.text);
    assert!(!out.text.contains("inline"), "{}", out.text);
    assert!(!out.text.contains("must_use"), "{}", out.text);
    assert!(out.findings.is_empty(), "{:?}", out.findings);
    assert_eq!(out.items, 1);
    assert_eq!(out.items_clean, 1);
}

#[test]
fn never_writes_contracts() {
    let out = convert(
        "/// Doubles.\nfn f(x: u64) -> u64 { assert!(x < 10); x * 2 }\n",
        "u",
    )
    .unwrap();
    assert!(!out.text.contains("requires"), "{}", out.text);
    assert!(!out.text.contains("ensures"), "{}", out.text);
    assert!(
        out.text.contains("#[summary(\"Doubles.\")]"),
        "{}",
        out.text
    );
    assert_eq!(out.findings.len(), 1);
    assert_eq!(out.findings[0].kind, "macro invocation");
}

#[test]
fn integer_match_becomes_an_if_chain() {
    let src =
        "fn v(c: u8) -> u8 { match c { b'a'..=b'f' => c - 87, b'0' | b'1' => 0, _ => 16 } }\n";
    let out = convert(src, "u").unwrap();
    assert!(
        out.text.contains("if c >= b'a' && c <= b'f'"),
        "{}",
        out.text
    );
    assert!(
        out.text.contains("(c == b'0') || (c == b'1')"),
        "{}",
        out.text
    );
    assert!(!out.text.contains("match"), "{}", out.text);
    assert!(out.findings.is_empty(), "{:?}", out.findings);
}

#[test]
fn a_match_with_a_binding_is_reported_not_guessed() {
    let src = "fn v(c: u8) -> u8 { match c { 0 => 1, x => x } }\n";
    let out = convert(src, "u").unwrap();
    assert!(out.text.contains("match c"), "{}", out.text);
    assert_eq!(out.kinds().get("literal pattern"), Some(&1));
}

#[test]
fn reports_carry_the_line() {
    let src = "fn f() -> u8 {\n    let p = (1, 2);\n    0\n}\n";
    let out = convert(src, "u").unwrap();
    let t: Vec<_> = out.findings.iter().map(|f| (f.line, f.kind)).collect();
    assert_eq!(t, vec![(2, "let without a type"), (2, "tuple expression")]);
}

#[test]
fn iterators_closures_and_char_casts_are_reported() {
    let src = "fn f(s: &[u8]) -> u64 { let n: u64 = s.iter().map(|b| *b as u64).sum(); let c: char = s[0] as char; n }\n";
    let k = kinds(src);
    assert!(k.contains(&"iterator method"), "{k:?}");
    assert!(k.contains(&"closure"), "{k:?}");
    assert!(k.contains(&"cast to char"), "{k:?}");
}

#[test]
fn as_ref_parameters_become_slices() {
    let src = "pub fn f<T: AsRef<[u8]>>(data: T) -> usize { let data = data.as_ref(); data.len() }\npub fn g<T: AsRef<[u8]>>(d: T) -> usize { d.as_ref().len() }\n";
    let out = convert(src, "u").unwrap();
    assert!(
        out.text.contains("fn f(data: &[u8]) -> usize"),
        "{}",
        out.text
    );
    assert!(!out.text.contains("as_ref"), "{}", out.text);
    assert!(out.text.contains("d.len()"), "{}", out.text);
    assert!(out.findings.is_empty(), "{:?}", out.findings);
}

#[test]
fn named_variant_fields_become_positional_across_files() {
    let error = "#[derive(Debug)]\npub enum E { Bad { c: char, index: usize }, Odd }\n";
    let lib = "use crate::error::E;\nfn f(c: char, i: usize) -> E { E::Bad { index: i, c } }\nfn g(e: E) -> usize { match e { E::Bad { c, index } => index, E::Odd => 0 } }\n";
    let outs = convert_all(&[(lib, "lib"), (error, "error")]).unwrap();
    assert!(
        outs[1].text.contains("Bad(char, usize)"),
        "{}",
        outs[1].text
    );
    assert_eq!(outs[1].kinds().get("derive"), Some(&1));
    assert!(
        outs[0].text.contains("error::E::Bad(c, i)"),
        "{}",
        outs[0].text
    );
    assert!(
        outs[0].text.contains("error::E::Bad(c, index) => index"),
        "{}",
        outs[0].text
    );
    assert!(outs[0].text.contains("-> error::E"), "{}", outs[0].text);
}

#[test]
fn items_without_a_counterpart_are_dropped_and_reported() {
    let src = "use core::iter;\nmacro_rules! m { () => {} }\nm!();\nimpl core::fmt::Display for X { }\n#[cfg(test)]\nmod test { }\nmod other;\nstruct X { a: u8 }\n";
    let out = convert(src, "u").unwrap();
    assert_eq!(out.items, 7);
    assert_eq!(out.items_emitted, 1);
    let k = out.kinds();
    for kind in [
        "use",
        "macro definition",
        "macro invocation",
        "impl of a standard-library trait",
        "test module",
        "module declaration",
    ] {
        assert_eq!(k.get(kind), Some(&1), "{kind}: {k:?}");
    }
}

#[test]
fn byte_string_constants_become_arrays() {
    let out = convert("const T: &[u8; 3] = b\"abc\";\n", "u").unwrap();
    assert!(
        out.text.contains("const T: [u8; 3] = [97, 98, 99];"),
        "{}",
        out.text
    );
    assert!(out.findings.is_empty(), "{:?}", out.findings);
}

#[test]
fn literal_suffixes_are_dropped() {
    let out = convert("fn f() -> [u8; 4] { [0_u8; 4] }\n", "u").unwrap();
    assert!(out.text.contains("[0; 4]"), "{}", out.text);
}

#[test]
fn let_types_come_from_initializers_that_name_them() {
    let src = "struct P { x: u64 }\nimpl P { fn new() -> P { P { x: 0 } } fn get(&self) -> u64 { let a = self.x; let b = [0u8; 8]; let c = u64::from_le_bytes(b); let d = a.wrapping_add(c); let n = b.len(); let e = b[0]; let p = P::new(); let q = Self::new(); let f = (d >> 3) as u32; let g = a ^ 1; let mut i = 0; d } }\n";
    let out = convert(src, "u").unwrap();
    for t in [
        "let a: u64",
        "let b: [u8; 8]",
        "let c: u64",
        "let d: u64",
        "let n: usize",
        "let e: u8",
        "let p: P",
        "let q: P",
        "let f: u32",
        "let g: u64",
    ] {
        assert!(out.text.contains(t), "{t}: {}", out.text);
    }
    let lets: Vec<_> = out
        .findings
        .iter()
        .filter(|f| f.kind == "let without a type")
        .collect();
    assert_eq!(lets.len(), 1, "{:?}", out.findings);
    assert!(lets[0].reason.contains("let mut i"), "{:?}", lets);
}

#[test]
fn unsafe_and_paths_from_other_crates_are_reported_where_they_occur() {
    let src = "use core::mem;\nuse digest::Digest;\nunsafe fn f(x: &[u8]) -> usize { mem::size_of::<u64>() + x.len() }\nfn g<D: Digest>() -> usize { unsafe { f(&[]) } }\n";
    let k = convert(src, "u").unwrap().kinds();
    assert_eq!(k.get("unsafe"), Some(&2), "{k:?}");
    assert_eq!(k.get("path from another crate"), Some(&2), "{k:?}");
    assert_eq!(k.get("use"), Some(&2), "{k:?}");
}

#[test]
fn if_let_and_while_let_are_reported() {
    let src = "fn f(o: Option<u64>, v: &[u8]) -> u64 { if let Some(x) = o { return x; } let mut i: usize = 0; while let Some(b) = v.get(i) { i += 1; } 0 }\n";
    let k = convert(src, "u").unwrap().kinds();
    assert_eq!(k.get("if let"), Some(&1), "{k:?}");
    assert_eq!(k.get("while let"), Some(&1), "{k:?}");
}

#[test]
fn type_aliases_and_associated_constants_are_named() {
    let src =
        "type Chunk = u32;\nstruct S { a: u32 }\nimpl S { pub const EMPTY: Self = S { a: 0 }; }\n";
    let k = convert(src, "u").unwrap().kinds();
    assert_eq!(k.get("type alias"), Some(&1), "{k:?}");
    assert_eq!(k.get("associated constant"), Some(&1), "{k:?}");
    assert_eq!(k.get("item"), None, "{k:?}");
}

#[test]
fn use_of_self_in_a_group_names_the_module() {
    let src = "use core::ptr::{self, NonNull};\nstruct S { a: u8 }\nimpl S { fn f(&self) -> u8 { self.a } fn g(&self) -> usize { ptr::null::<u8>() as usize } }\n";
    let out = convert(src, "u").unwrap();
    let paths: Vec<_> = out
        .findings
        .iter()
        .filter(|f| f.kind == "path from another crate")
        .map(|f| f.reason.clone())
        .collect();
    assert_eq!(paths.len(), 1, "{paths:?}");
    assert!(paths[0].contains("core::ptr"), "{paths:?}");
}

fn checkable(inputs: &[(&str, &str)], root: Option<&str>) -> Vec<rust2bmb::Output> {
    let options = rust2bmb::Options {
        root: root.map(str::to_string),
        checkable: true,
    };
    rust2bmb::convert_all_with(inputs, &options).unwrap()
}

#[test]
fn checkable_leaves_out_what_carries_a_report() {
    // The function with a tuple is reported and left out; the other stays.
    let src = "fn a(x: u8) -> u8 { x }\nfn b(x: u8) -> (u8, u8) { (x, x) }\n";
    let plain = convert(src, "u").unwrap();
    assert!(plain.text.contains("fn b"), "{}", plain.text);
    let out = &checkable(&[(src, "u")], None)[0];
    assert!(out.text.contains("fn a"), "{}", out.text);
    assert!(!out.text.contains("fn b"), "{}", out.text);
    assert_eq!(out.left_out, 1);
    // The reports are the same either way.
    assert_eq!(out.findings, plain.findings);
}

#[test]
fn checkable_keeps_the_clean_functions_of_an_impl() {
    let src = "struct S { x: u8 }\nimpl S {\n    fn a(&self) -> u8 { self.x }\n    fn b(&self) -> (u8, u8) { (self.x, self.x) }\n}\n";
    let out = &checkable(&[(src, "u")], None)[0];
    assert!(out.text.contains("fn a"), "{}", out.text);
    assert!(!out.text.contains("fn b"), "{}", out.text);
    assert_eq!(out.left_out, 1);
}

#[test]
fn checkable_leaves_out_a_trait_impl_with_a_reported_function() {
    // The compiler wants every function of a trait in its impls.
    let src = "trait T { fn a(&self) -> u8; fn b(&self) -> u8; }\nstruct S { x: u8 }\nimpl T for S {\n    fn a(&self) -> u8 { self.x }\n    fn b(&self) -> u8 { let (p, _q) = (self.x, 0u8); p }\n}\n";
    let out = &checkable(&[(src, "u")], None)[0];
    assert!(out.text.contains("trait T"), "{}", out.text);
    assert!(!out.text.contains("impl T for S"), "{}", out.text);
}

#[test]
fn checkable_keeps_a_type_whose_derive_was_dropped() {
    let src = "#[derive(Clone)]\nstruct S { x: u8 }\n";
    let out = &checkable(&[(src, "u")], None)[0];
    assert!(out.text.contains("struct S"), "{}", out.text);
    assert_eq!(out.left_out, 0);
    assert_eq!(out.findings.len(), 1);
}

#[test]
fn checkable_writes_the_effects_a_body_settles() {
    let src = "fn leaf(x: u64) -> u64 { x.wrapping_add(1) }\n\
               fn calls(x: u64) -> u64 { leaf(x) + 1 }\n\
               fn grows(v: &mut Vec<u8>) { v.push(1); }\n\
               fn both(v: &mut Vec<u8>) -> u64 { grows(v); calls(2) }\n\
               fn outside(x: u64) -> u64 { elsewhere(x) }\n\
               fn through(x: u64) -> u64 { outside(x) }\n";
    let out = &checkable(&[(src, "u")], None)[0];
    let effects_of = |name: &str| {
        let at = out.text.find(&format!("fn {name}(")).unwrap();
        let before = &out.text[..at];
        let a = before.rfind("#[effects(").unwrap();
        before[a..].lines().next().unwrap().to_string()
    };
    assert_eq!(effects_of("leaf"), "#[effects(pure)]");
    assert_eq!(effects_of("calls"), "#[effects(pure)]");
    assert_eq!(effects_of("grows"), "#[effects(alloc)]");
    assert_eq!(effects_of("both"), "#[effects(alloc)]");
    // A call the tool cannot name leaves the choice open, and so does a
    // call of such a function.
    assert_eq!(effects_of("outside"), "#[effects(TODO)]");
    assert_eq!(effects_of("through"), "#[effects(TODO)]");
    assert_eq!(out.effects_written, 4);
}

#[test]
fn effects_are_not_chosen_unless_asked() {
    let out = convert("fn leaf(x: u64) -> u64 { x }\n", "u").unwrap();
    assert!(out.text.contains("#[effects(TODO)]"), "{}", out.text);
}

#[test]
fn effects_of_mutual_recursion_and_methods() {
    let src = "struct S { x: u64 }\n\
               impl S {\n    fn get(&self) -> u64 { self.x }\n    fn make(x: u64) -> S { S { x } }\n}\n\
               fn ping(n: u64) -> u64 { if n == 0 { 0 } else { pong(n - 1) } }\n\
               fn pong(n: u64) -> u64 { if n == 0 { 1 } else { ping(n - 1) } }\n\
               fn uses(s: &S) -> u64 { s.get() + S::make(1).get() }\n";
    let out = &checkable(&[(src, "u")], None)[0];
    assert!(!out.text.contains("TODO)]"), "{}", out.text);
    assert_eq!(
        out.text.matches("#[effects(pure)]").count(),
        5,
        "{}",
        out.text
    );
}

#[test]
fn const_fn_is_a_fn() {
    let out = convert("const fn f(x: u8) -> u8 { x }\n", "u").unwrap();
    assert!(out.text.contains("    fn f(x: u8) -> u8"), "{}", out.text);
    assert!(!out.text.contains("const fn"), "{}", out.text);
    assert!(out.findings.is_empty(), "{:?}", out.findings);
}

#[test]
fn self_in_an_impl_is_the_type() {
    let src = "struct S { x: u8 }\nimpl S {\n    fn new(x: u8) -> Self { Self { x } }\n    fn again(&self) -> Self { Self::new(self.x) }\n}\n";
    let out = convert(src, "u").unwrap();
    assert!(out.text.contains("fn new(x: u8) -> S"), "{}", out.text);
    assert!(out.text.contains("S { x: x }"), "{}", out.text);
    assert!(out.text.contains("S::new(self.x)"), "{}", out.text);
    assert!(!out.text.contains("Self"), "{}", out.text);
}

#[test]
fn use_of_a_root_item_is_written_with_the_root_unit() {
    let root = "pub struct V { pub x: u8 }\n";
    let other = "use crate::V;\nfn f(v: &V) -> u8 { v.x }\n";
    let options = rust2bmb::Options {
        root: Some("lib".to_string()),
        checkable: false,
    };
    let outs = rust2bmb::convert_all_with(&[(root, "lib"), (other, "m")], &options).unwrap();
    assert!(
        outs[1].text.contains("fn f(v: &lib::V) -> u8"),
        "{}",
        outs[1].text
    );
    assert!(outs[1].findings.is_empty(), "{:?}", outs[1].findings);
    // Without a root file among the inputs the `use` stays reported.
    let alone = convert(other, "m").unwrap();
    assert_eq!(alone.findings.len(), 1, "{:?}", alone.findings);
}

#[test]
fn or_patterns_and_unsafe_impls_are_reported() {
    let src = "enum E { A, B, C }\nfn f(e: E) -> u8 { match e { E::A | E::B => 1, E::C => 2 } }\n";
    assert!(kinds(src).contains(&"or pattern"), "{:?}", kinds(src));
    let src = "struct S { x: u8 }\nunsafe impl Send for S {}\n";
    assert!(kinds(src).contains(&"unsafe"), "{:?}", kinds(src));
}

// ---- extract: what a port starts from ----

const ORIGIN: &str = r#"
/// Encodes bytes.
///
/// Second paragraph.
pub fn encode<T: AsRef<[u8]>>(data: T) -> String { String::new() }
fn private() {}
pub struct V;
impl V {
    pub const fn new(major: u64) -> Self { V }
    fn hidden(&self) {}
    pub fn matches(&self, other: &V) -> bool { true }
}
pub trait ToHex { fn encode_hex(&self) -> String; }
mod inner { pub fn unreachable_from_outside() {} }
#[cfg(test)]
mod test {
    #[test]
    fn test_encode() {
        assert_eq!(encode("foobar"), "666f6f626172");
        assert!(decode(b"\x00z").is_err());
        assert_to_string(err, "empty string");
    }
    #[test]
    #[should_panic]
    fn test_panics() { helper(); }
}
"#;

#[test]
fn extract_lists_public_functions_with_owner_and_summary() {
    let found = rust2bmb::extract::extract(&[("lib.rs", ORIGIN)]).unwrap();
    let names: Vec<(Option<&str>, &str)> = found
        .functions
        .iter()
        .map(|f| (f.owner.as_deref(), f.name.as_str()))
        .collect();
    assert_eq!(
        names,
        [
            (None, "encode"),
            (Some("V"), "new"),
            (Some("V"), "matches"),
            (Some("ToHex"), "encode_hex"),
        ]
    );
    let encode = &found.functions[0];
    assert_eq!(encode.summary.as_deref(), Some("Encodes bytes."));
    assert_eq!(
        encode.signature,
        "fn encode<T: AsRef<[u8]>>(data: T) -> String"
    );
    assert_eq!(encode.params, [("data".to_string(), "T".to_string())]);
    assert_eq!(encode.returns, "String");
    let matches = &found.functions[2];
    assert_eq!(matches.params[0], ("self".to_string(), "&Self".to_string()));
    assert_eq!(matches.params[1], ("other".to_string(), "&V".to_string()));
}

#[test]
fn extract_lists_tests_with_their_assertions_and_literals() {
    let found = rust2bmb::extract::extract(&[("lib.rs", ORIGIN)]).unwrap();
    assert_eq!(found.tests.len(), 2);
    let t = &found.tests[0];
    assert_eq!(t.name, "test_encode");
    assert!(!t.should_panic);
    let seen: Vec<(&str, Vec<&str>)> = t
        .assertions
        .iter()
        .map(|a| {
            (
                a.name.as_str(),
                a.literals.iter().map(String::as_str).collect(),
            )
        })
        .collect();
    assert_eq!(
        seen,
        [
            ("assert_eq", vec!["foobar", "666f6f626172"]),
            ("assert", vec!["\\x00z"]),
            ("assert_to_string", vec!["empty string"]),
        ]
    );
    assert_eq!(t.assertions[0].args[0], "encode(\"foobar\")");
    assert!(found.tests[1].should_panic);
    assert!(found.tests[1].assertions.is_empty());
}

#[test]
fn extract_writes_json_and_a_case_skeleton_of_comments() {
    let found = rust2bmb::extract::extract(&[("lib.rs", ORIGIN)]).unwrap();
    let json = found.json();
    assert!(json.contains("\"name\": \"encode\""));
    assert!(json.contains("\"owner\": \"V\""));
    assert!(json.contains("\"literals\": [\"foobar\", \"666f6f626172\"]"));
    let cases = found.cases_skeleton();
    assert!(cases.lines().all(|l| l.is_empty() || l.starts_with('#')));
    assert!(cases.contains("# ---- lib.rs ----"));
    assert!(cases.contains("# test_encode\n#   assert_eq!(encode(\"foobar\"), \"666f6f626172\")"));
    assert!(cases.contains("#   assert_to_string(err, \"empty string\")"));
    assert!(cases.contains("# test_panics (should panic)"));
}

#[test]
fn extract_reports_which_file_does_not_parse() {
    let err = rust2bmb::extract::extract(&[("a.rs", "fn ok() {}"), ("b.rs", "fn (")]).unwrap_err();
    assert_eq!(err.0, 1);
}

#[test]
fn extract_lists_the_rows_of_a_table_test() {
    let src = "#[rstest]\n#[case(date!(2019-01-01), Monday, -1)]\n#[case::leap(date!(2020-02-29), Saturday, 2)]\n\
               fn weekday(#[case] d: Date, #[case] w: Weekday, #[case] n: i8) { assert_eq!(d.weekday(), w); }\n\
               fn case(#[case] x: u8) {}\n";
    let found = rust2bmb::extract::extract(&[("t.rs", src)]).unwrap();
    assert_eq!(found.tests.len(), 1);
    let t = &found.tests[0];
    assert_eq!((t.name.as_str(), t.assertions.len()), ("weekday", 1));
    assert_eq!(t.cases.len(), 2);
    assert_eq!(t.cases[0][1..], ["Monday", "- 1"]);
    assert_eq!(t.cases[1][1], "Saturday");
    assert!(found.json().contains("\"cases\": [["));
    let skeleton = found.cases_skeleton();
    let rows = skeleton.lines().filter(|l| l.starts_with("#     case("));
    assert_eq!(rows.count(), 2);
}

#[test]
fn reference_serves_what_it_can_read_and_write() {
    let src = "type Out = Result<usize, E>;\n\
               pub fn count(a: &str, n: u8) -> Out { Ok(0) }\n\
               pub fn decode(s: impl AsRef<[u8]>) -> Option<Vec<char>> { None }\n\
               pub fn own<T: AsRef<str>>(s: T) -> String { String::new() }\n\
               pub fn many(a: &[char]) -> bool { true }\n\
               impl S { pub fn new(x: i32) -> S { S } pub fn get(&self) -> u8 { 0 } pub fn free(c: char) -> bool { true } }\n";
    let test = "#[test] fn t() { assert_eq!(count(\"ab\", 1), want![b\"cd\", \"ab\"]); }";
    let files = [("c/src/a.rs", src), ("c/tests/t.rs", test)];
    let found = rust2bmb::extract::extract(&files).unwrap();
    let r = rust2bmb::reference::reference(
        &found,
        &[
            ("x/src/lib.rs", "pub mod a;"),
            ("x/src/a.rs", src),
            ("x/tests/all.rs", test),
        ],
        "some-crate",
        "1.2.3",
        "port",
        "",
    );
    assert_eq!(r.served, 4);
    let left = [
        "a::many: fn many(a: &[char]) -> bool",
        "a::S::new: fn new(x: i32) -> S",
        "a::S::get: fn get(&self) -> u8",
    ];
    assert_eq!(r.left, left);
    assert!(r.cargo_toml.contains("some-crate = \"=1.2.3\""));
    assert!(r
        .main_rs
        .contains("some_crate::a::count(text(a[1]), text(a[2]).parse().unwrap())"));
    assert!(r.main_rs.contains("// by hand: a::many"));
    assert!(r.driver_bmb.contains("match port::count(a1.as_str(), a2)"));
    assert!(r.driver_bmb.contains("port::decode(a1.as_slice())"));
    assert!(r
        .functions_json
        .contains("[\"a::count\", [\"text\", \"u8\"]]"));
    assert!(r
        .functions_json
        .contains("\"seeds\": [\n    \"ab\",\n    \"cd\"\n  ]"));
}

#[test]
fn reference_gives_text_where_a_bound_takes_it() {
    let src = "pub fn cow<'a>(raw: impl Into<Cow<'a, str>>) -> Cow<'a, str> { raw.into() }\n\
               pub fn owned<S: Into<String>>(s: S) -> String { s.into() }\n\
               pub fn bytes<B>(b: B) -> bool where B: Into<Vec<u8>> { true }\n\
               pub fn shown(s: impl ToString) -> String { s.to_string() }\n\
               pub fn more<T: AsRef<str> + Clone>(t: T) -> bool { true }\n\
               pub fn other<TT: AsRef<str>, T: Iterator>(a: TT, t: T) -> bool { true }\n\
               pub fn path(p: impl AsRef<Path>) -> bool { true }\n";
    let found = rust2bmb::extract::extract(&[("c/src/a.rs", src)]).unwrap();
    let files = [("x/src/lib.rs", "pub mod a;"), ("x/src/a.rs", src)];
    let r = rust2bmb::reference::reference(&found, &files, "c", "1.0.0", "p", "");
    assert_eq!(r.served, 4);
    let left: Vec<_> = r
        .left
        .iter()
        .map(|x| x.split(':').nth(2).unwrap())
        .collect();
    assert_eq!(left, ["more", "other", "path"]);
    for call in ["c::a::cow(text(a[1]))", "c::a::bytes(a[1])"] {
        assert!(r.main_rs.contains(call), "{call}");
    }
    assert!(r.driver_bmb.contains("p::owned(a1.as_str())"));
}

#[test]
fn reference_calls_the_port_as_it_is_declared() {
    let src = "pub fn decode(s: &str) -> Option<Vec<char>> { None }\n\
               pub fn text(s: &str) -> Option<String> { None }\n\
               pub fn far(a: &str, n: u16) -> Result<usize, E> { Ok(0) }\n\
               pub fn words(s: &str) -> Option<Vec<String>> { None }\n\
               pub fn gone(s: &str) -> bool { true }\n";
    let port = "mod p {\n    fn decode(s: &[u8]) -> (r: Result<Vec<char>, usize>)\n        ensures true,\n    {\n    }\n\n    fn text(s: &str) -> Option<String> {\n    }\n\n    fn far(a: &str, n: u16) -> Option<usize> {\n    }\n\n    fn words(s: &[u8]) -> (r: Option<Vec<Vec<u8>>>)\n        ensures true,\n    {\n    }\n}\n";
    let found = rust2bmb::extract::extract(&[("c/src/a.rs", src)]).unwrap();
    let r = rust2bmb::reference::reference(
        &found,
        &[("c/src/lib.rs", "pub mod a;"), ("c/src/a.rs", src)],
        "c",
        "1.0.0",
        "p",
        port,
    );
    assert_eq!(
        (r.served, r.left),
        (
            4,
            vec!["a::gone: not in the port with these arguments".into()]
        )
    );
    let decode = "match p::decode(a1.as_bytes()) { Ok(v) => { o.push(b'S'); o.push(b'[');";
    assert!(r.driver_bmb.contains(decode), "{}", r.driver_bmb);
    assert!(r.driver_bmb.contains("Err(e) => { o.push(b'N'); }"));
    let text = "match p::text(a1.as_str()) { None => { o.push(b'N'); }, Some(";
    assert!(r.driver_bmb.contains(text));
    let far = "let a2: u16 = given_in(q, 2, 0, 65535) as u16; match p::far(a1.as_str(), a2) { None => { o.push(b'E'); }";
    assert!(r.driver_bmb.contains(far), "{}", r.driver_bmb);
    assert!(
        r.driver_bmb.contains("[iv2].as_slice()"),
        "{}",
        r.driver_bmb
    );
}

#[test]
fn reference_makes_a_value_of_the_crate_from_its_text() {
    let root = "mod inner;\npub use inner::Name;\n\
                pub fn show(s: &str) -> Result<String, Error> { todo!() }\n\
                pub struct Req { a: u8 }\n\
                impl Req {\n\
                    pub fn parse(s: &str) -> Result<Self, Error> { todo!() }\n\
                    pub fn matches(&self, name: &Name) -> bool { true }\n\
                    pub fn order(&self, other: &Self) -> Ordering { todo!() }\n\
                    pub fn set(&mut self, n: u8) {}\n\
                }\n\
                impl std::fmt::Display for Req {}\n\
                impl std::fmt::Display for Unmade {}\n";
    let inner = "pub struct Name<'a> { s: &'a str }\n\
                 impl FromStr for Name<'_> { type Err = Error; }\n\
                 impl fmt::Display for Name<'_> {}\n\
                 pub fn hidden(s: &str) -> bool { true }\n";
    let port = "mod p {\n    fn to_text(s: &str) -> Result<String, Error> {\n    }\n\n    fn read_name(s: &str) -> (r: Option<Name>)\n        ensures true,\n    {\n    }\n\n    fn parse_req(s: &[u8]) -> (r: Result<Req, Error>)\n        ensures true,\n    {\n    }\n\n    fn name_matches(n: &Name, m: &Name) -> bool {\n    }\n\n    fn req_matches(r: &Req, n: &Name) -> (y: bool)\n        ensures true,\n    {\n    }\n\n    fn order(a: &Req, b: &Req) -> i8 {\n    }\n\n    fn print_req(r: &Req) -> (t: Vec<u8>)\n        ensures true,\n    {\n    }\n\n    fn write(n: &Name) -> Option<String> {\n    }\n}\n";
    let files = [("c/src/lib.rs", root), ("c/src/inner.rs", inner)];
    let found = rust2bmb::extract::extract(&files).unwrap();
    let r = rust2bmb::reference::reference(&found, &files, "c", "1.0.0", "p", port);
    assert_eq!(r.served, 6, "{:?}", r.left);
    for l in [
        "hidden: in a private module",
        "show: not in the port with these arguments",
    ] {
        assert!(r.left.contains(&l.to_string()), "{:?}", r.left);
    }
    for (program, holds) in [
        (
            &r.main_rs,
            "let Some(m1) = c::Req::parse(text(a[1])).ok() else { o.push(b'!'); return; };",
        ),
        (
            &r.main_rs,
            "let Some(m2) = <c::Name as std::str::FromStr>::from_str(text(a[2])).ok() else",
        ),
        (&r.main_rs, "o.push(if c::Req::matches(&m1, &m2) {"),
        (&r.main_rs, "c::Req::order(&m1, &m2) as i8"),
        (
            &r.driver_bmb,
            "match p::parse_req(a1.as_bytes()) { Ok(m1) => { match p::read_name(a2.as_str()) { None => { o.push(b'!'); }, Some(m2) => { let v1: bool = p::req_matches(&m1, &m2);",
        ),
        (&r.driver_bmb, "let v1: i8 = p::order(&m1, &m2);"),
        // What `Display` writes, by the port's name; it may have no such text.
        (&r.main_rs, "c::Req::to_string(&m1)"),
        (&r.main_rs, "c::Name::to_string(&m1)"),
        (&r.driver_bmb, "p::print_req(&m1)"),
        (
            &r.driver_bmb,
            "match p::write(&m1) { None => { o.push(b'!'); }, Some(v) => {",
        ),
        (
            &r.functions_json,
            "[\"Req::matches\", [\"text\", \"text\"]]",
        ),
    ] {
        assert!(program.contains(holds), "{holds}\n{program}");
    }
}
