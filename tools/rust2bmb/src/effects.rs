//! The effects of a function, where its body settles them by syntax alone.
//!
//! BMB's effects are a set of `alloc`, `io`, `nondet` and `panic`, and `pure`
//! is the empty set. A function's required effects are those of its own
//! operations together with the declared effects of what it calls, and a
//! declaration wider than required is accepted. So a function gets a set
//! here only when every call in its body is known: a function of the crate
//! whose own set is known, a constructor, or an operation of the built-in
//! types from the lists below. One call the tool cannot name leaves
//! `#[effects(TODO)]`. `bmb check` stays the judge: a set written too narrow
//! is E0606 there.

use std::collections::{BTreeSet, HashMap, HashSet};

use syn::visit::{self, Visit};
use syn::{parse_quote, Attribute, Block, Expr, ImplItem, Item, TraitItem, Type};

const INTEGERS: &[&str] = &[
    "u8", "u16", "u32", "u64", "u128", "usize", "i8", "i16", "i32", "i64", "i128", "isize",
];

/// Methods of the built-in types that neither allocate nor reach outside.
const PURE_METHODS: &[&str] = &[
    "len",
    "is_empty",
    "wrapping_add",
    "wrapping_sub",
    "wrapping_mul",
    "wrapping_neg",
    "wrapping_shl",
    "wrapping_shr",
    "checked_add",
    "checked_sub",
    "checked_mul",
    "checked_div",
    "saturating_add",
    "saturating_sub",
    "saturating_mul",
    "rotate_left",
    "rotate_right",
    "to_le_bytes",
    "to_be_bytes",
    "count_ones",
    "count_zeros",
    "leading_zeros",
    "trailing_zeros",
    "leading_ones",
    "trailing_ones",
    "swap_bytes",
    "reverse_bits",
    "is_power_of_two",
    "as_slice",
    "as_bytes",
    "as_str",
    "is_char_boundary",
    "copy_within",
    "pop",
    "truncate",
];

/// Methods of the built-in types that allocate.
const ALLOC_METHODS: &[&str] = &["push", "push_str", "clone", "to_string", "to_vec"];

/// Constructors of the built-in types that allocate.
const ALLOC_TYPES: &[&str] = &["Vec", "String", "Box"];

/// A function of the crate: its own effects (`None`: a call the tool cannot
/// name) and the functions of the crate it calls.
struct Info {
    own: Option<BTreeSet<&'static str>>,
    calls: Vec<String>,
}

/// What the crate declares, for naming what a call calls.
#[derive(Default)]
struct Names {
    /// `f` and `T::f`.
    fns: HashSet<String>,
    /// method name -> the `T::f` with that name.
    methods: HashMap<String, Vec<String>>,
    /// Structs and enums.
    types: HashSet<String>,
    /// Unit names: `unit::f` is `f`.
    units: HashSet<String>,
}

struct Calls<'a> {
    names: &'a Names,
    self_ty: Option<&'a str>,
    own: Option<BTreeSet<&'static str>>,
    calls: Vec<String>,
}

impl Calls<'_> {
    fn unknown(&mut self) {
        self.own = None;
    }

    fn effect(&mut self, e: &'static str) {
        if let Some(s) = &mut self.own {
            s.insert(e);
        }
    }

    fn path_call(&mut self, path: &syn::Path) {
        let mut segs: Vec<String> = path.segments.iter().map(|s| s.ident.to_string()).collect();
        while segs.len() > 1 && (segs[0] == "crate" || self.names.units.contains(&segs[0])) {
            segs.remove(0);
        }
        match segs.as_slice() {
            [f] => {
                if matches!(f.as_str(), "Some" | "Ok" | "Err") || self.names.types.contains(f) {
                    // a constructor
                } else if self.names.fns.contains(f) {
                    self.calls.push(f.clone());
                } else {
                    self.unknown();
                }
            }
            [.., t, f] => {
                let t = match (t.as_str(), self.self_ty) {
                    ("Self", Some(s)) => s.to_string(),
                    _ => t.clone(),
                };
                let key = format!("{t}::{f}");
                if self.names.fns.contains(&key) {
                    self.calls.push(key);
                } else if self.names.types.contains(&t) {
                    // a variant of an enum of the crate
                } else if ALLOC_TYPES.contains(&t.as_str()) {
                    self.effect("alloc");
                } else if !INTEGERS.contains(&t.as_str()) {
                    self.unknown();
                }
            }
            [] => self.unknown(),
        }
    }
}

impl<'ast> Visit<'ast> for Calls<'_> {
    fn visit_expr(&mut self, e: &'ast Expr) {
        match e {
            Expr::Call(c) => match &*c.func {
                Expr::Path(p) => self.path_call(&p.path),
                _ => self.unknown(),
            },
            Expr::MethodCall(m) => {
                let name = m.method.to_string();
                if ALLOC_METHODS.contains(&name.as_str()) {
                    self.effect("alloc");
                } else if let Some(keys) = self.names.methods.get(&name) {
                    self.calls.extend(keys.iter().cloned());
                } else if !PURE_METHODS.contains(&name.as_str()) {
                    self.unknown();
                }
            }
            Expr::Macro(_)
            | Expr::Closure(_)
            | Expr::Unsafe(_)
            | Expr::Await(_)
            | Expr::Async(_) => self.unknown(),
            _ => {}
        }
        visit::visit_expr(self, e);
    }

    fn visit_stmt_macro(&mut self, _: &'ast syn::StmtMacro) {
        self.unknown();
    }

    fn visit_item(&mut self, _: &'ast Item) {
        // An item inside a body is not something BMB has.
        self.unknown();
    }
}

fn type_name(t: &Type) -> Option<String> {
    match t {
        Type::Path(p) => p.path.segments.last().map(|s| s.ident.to_string()),
        _ => None,
    }
}

fn is_todo(a: &Attribute) -> bool {
    a.path().is_ident("effects") && a.parse_args::<syn::Ident>().is_ok_and(|i| i == "TODO")
}

fn info(names: &Names, self_ty: Option<&str>, body: &Block) -> Info {
    let mut c = Calls {
        names,
        self_ty,
        own: Some(BTreeSet::new()),
        calls: Vec::new(),
    };
    c.visit_block(body);
    Info {
        own: c.own,
        calls: c.calls,
    }
}

/// Replaces `#[effects(TODO)]` by the set the body settles, over the units
/// of one crate (each given with its name). Returns how many functions got
/// a set.
pub(crate) fn infer(units: &mut [(String, Vec<Item>)]) -> usize {
    let mut names = Names::default();
    for (unit, items) in units.iter() {
        names.units.insert(unit.clone());
        for item in items {
            match item {
                Item::Fn(f) => {
                    names.fns.insert(f.sig.ident.to_string());
                }
                Item::Struct(s) => {
                    names.types.insert(s.ident.to_string());
                }
                Item::Enum(e) => {
                    names.types.insert(e.ident.to_string());
                }
                Item::Impl(i) => {
                    if let Some(t) = type_name(&i.self_ty) {
                        for ii in &i.items {
                            if let ImplItem::Fn(f) = ii {
                                let key = format!("{t}::{}", f.sig.ident);
                                names
                                    .methods
                                    .entry(f.sig.ident.to_string())
                                    .or_default()
                                    .push(key.clone());
                                names.fns.insert(key);
                            }
                        }
                    }
                }
                _ => {}
            }
        }
    }
    // A function of an impl of a trait is also what a declaration of the
    // trait stands for: `Trait::f` calls every `T::f` of its impls.
    let mut infos: HashMap<String, Info> = HashMap::new();
    for (_, items) in units.iter() {
        for item in items {
            match item {
                Item::Fn(f) => {
                    infos.insert(f.sig.ident.to_string(), info(&names, None, &f.block));
                }
                Item::Impl(i) => {
                    let Some(t) = type_name(&i.self_ty) else {
                        continue;
                    };
                    let tr = i
                        .trait_
                        .as_ref()
                        .and_then(|(_, p, _)| p.segments.last().map(|s| s.ident.to_string()));
                    for ii in &i.items {
                        if let ImplItem::Fn(f) = ii {
                            let key = format!("{t}::{}", f.sig.ident);
                            infos.insert(key.clone(), info(&names, Some(&t), &f.block));
                            if let Some(tr) = &tr {
                                infos
                                    .entry(format!("{tr}::{}", f.sig.ident))
                                    .or_insert(Info {
                                        own: Some(BTreeSet::new()),
                                        calls: Vec::new(),
                                    })
                                    .calls
                                    .push(key);
                            }
                        }
                    }
                }
                _ => {}
            }
        }
    }
    // The least sets closed under the calls; unknown spreads to the callers.
    let mut sets: HashMap<String, Option<BTreeSet<&'static str>>> = infos
        .iter()
        .map(|(k, i)| (k.clone(), i.own.clone()))
        .collect();
    loop {
        let mut changed = false;
        for (k, i) in &infos {
            let Some(mut s) = sets[k].clone() else {
                continue;
            };
            let mut known = true;
            for c in &i.calls {
                match sets.get(c) {
                    Some(Some(cs)) => s.extend(cs.iter().copied()),
                    _ => known = false,
                }
            }
            let new = known.then_some(s);
            if new != sets[k] {
                sets.insert(k.clone(), new);
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }
    let mut written = 0;
    let mut write = |attrs: &mut Vec<Attribute>, key: &str| {
        let Some(Some(set)) = sets.get(key) else {
            return;
        };
        for a in attrs.iter_mut() {
            if is_todo(a) {
                let idents: Vec<syn::Ident> = if set.is_empty() {
                    vec![parse_quote!(pure)]
                } else {
                    set.iter()
                        .map(|e| syn::Ident::new(e, proc_macro2::Span::call_site()))
                        .collect()
                };
                *a = parse_quote!(#[effects(#(#idents),*)]);
                written += 1;
            }
        }
    };
    for (_, items) in units.iter_mut() {
        for item in items.iter_mut() {
            match item {
                Item::Fn(f) => write(&mut f.attrs, &f.sig.ident.to_string()),
                Item::Impl(i) => {
                    let Some(t) = type_name(&i.self_ty) else {
                        continue;
                    };
                    for ii in i.items.iter_mut() {
                        if let ImplItem::Fn(f) = ii {
                            write(&mut f.attrs, &format!("{t}::{}", f.sig.ident));
                        }
                    }
                }
                Item::Trait(t) => {
                    let name = t.ident.to_string();
                    for ti in t.items.iter_mut() {
                        if let TraitItem::Fn(f) = ti {
                            write(&mut f.attrs, &format!("{name}::{}", f.sig.ident));
                        }
                    }
                }
                _ => {}
            }
        }
    }
    written
}
