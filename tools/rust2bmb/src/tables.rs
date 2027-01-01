//! Constant tables. A table of a crate (the ranges of Unicode, the widths of
//! characters) is the part of a port that is all mechanical, and the largest:
//! `read` takes the `const` and `static` arrays of a file, `unit` writes one
//! of them as a BMB unit, `json` writes the rows of any.
//!
//! The unit keeps the table out of its callers' proofs: a contract names a
//! row by a `spec fn` whose body names another one, and only that one names
//! the array (a proof opens what the contracts of its callees name, and no
//! further).

use std::collections::HashMap;
use syn::{Expr, Item, Lit, Type, UnOp};

#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    Int(i128),
    Bool(bool),
    Text(String),
    /// A variant of an enum, or a constant that the file does not hold.
    Name(String),
    Array(Vec<Value>),
    Tuple(Vec<Value>),
}

#[derive(Debug)]
pub struct Table {
    /// With the modules of the file around it: `grapheme::grapheme_cat_table`.
    pub name: String,
    pub line: usize,
    pub rows: Vec<Value>,
    /// The types of what a row holds, in order.
    types: Vec<String>,
    /// How many values of each type the first row has: `([u8; 3], u8)` 3, 1.
    counts: Vec<usize>,
}

pub struct Tables {
    pub tables: Vec<Table>,
    /// Arrays that were not read, with the reason.
    pub left: Vec<String>,
    /// The variants of every enum of the file, in order.
    enums: HashMap<String, Vec<String>>,
}

fn value(e: &Expr) -> Result<Value, String> {
    let all = |l: &syn::punctuated::Punctuated<Expr, syn::Token![,]>| {
        l.iter().map(value).collect::<Result<Vec<_>, _>>()
    };
    Ok(match e {
        Expr::Lit(l) => match &l.lit {
            Lit::Int(i) => Value::Int(i.base10_parse().map_err(|e| e.to_string())?),
            Lit::Byte(b) => Value::Int(b.value().into()),
            Lit::Char(c) => Value::Int(u32::from(c.value()).into()),
            Lit::Bool(b) => Value::Bool(b.value),
            Lit::Str(s) => Value::Text(s.value()),
            Lit::ByteStr(s) => {
                Value::Array(s.value().iter().map(|b| Value::Int((*b).into())).collect())
            }
            _ => return Err("a literal of another kind".into()),
        },
        Expr::Unary(u) if matches!(u.op, UnOp::Neg(_)) => match value(&u.expr)? {
            Value::Int(i) => Value::Int(-i),
            _ => return Err("a minus before no number".into()),
        },
        Expr::Reference(r) => value(&r.expr)?,
        Expr::Paren(p) => value(&p.expr)?,
        Expr::Group(g) => value(&g.expr)?,
        Expr::Array(a) => Value::Array(all(&a.elems)?),
        Expr::Tuple(t) => Value::Tuple(all(&t.elems)?),
        Expr::Repeat(r) => match value(&r.len)? {
            Value::Int(n) if (0..1 << 24).contains(&n) => {
                Value::Array(vec![value(&r.expr)?; n as usize])
            }
            _ => return Err("an array of a length that is no number".into()),
        },
        Expr::Path(p) => match p.path.segments.last() {
            Some(s) => Value::Name(s.ident.to_string()),
            None => return Err("a path".into()),
        },
        // `Align128([..])`: a struct around an array says how it lies in memory.
        Expr::Call(c) if c.args.len() == 1 && matches!(&*c.func, Expr::Path(_)) => {
            match value(&c.args[0])? {
                v @ Value::Array(_) => v,
                _ => return Err("a call".into()),
            }
        }
        _ => return Err("an expression that is no literal".into()),
    })
}

/// What an element of the type holds, with arrays and tuples taken apart.
fn leaves(t: &Type, out: &mut Vec<String>) {
    match t {
        Type::Array(a) => leaves(&a.elem, out),
        Type::Slice(s) => leaves(&s.elem, out),
        Type::Reference(r) => leaves(&r.elem, out),
        Type::Paren(p) => leaves(&p.elem, out),
        Type::Tuple(t) => t.elems.iter().for_each(|e| leaves(e, out)),
        Type::Path(p) => {
            let Some(s) = p.path.segments.last() else {
                return;
            };
            if let syn::PathArguments::AngleBracketed(a) = &s.arguments {
                for a in &a.args {
                    if let syn::GenericArgument::Type(t) = a {
                        leaves(t, out);
                    }
                }
            } else {
                out.push(s.ident.to_string());
            }
        }
        _ => {}
    }
}

/// The element type of the array under references and wrappers.
fn element(t: &Type) -> Option<&Type> {
    match t {
        Type::Array(a) => Some(&a.elem),
        Type::Slice(s) => Some(&s.elem),
        Type::Reference(r) => element(&r.elem),
        Type::Path(p) => match &p.path.segments.last()?.arguments {
            syn::PathArguments::AngleBracketed(a) => a.args.iter().find_map(|a| match a {
                syn::GenericArgument::Type(t) => element(t),
                _ => None,
            }),
            _ => None,
        },
        _ => None,
    }
}

/// How many values stand in the row for each of the type's leaves.
fn counts(t: &Type, v: &Value, out: &mut Vec<usize>) {
    match (t, v) {
        (Type::Tuple(t), Value::Tuple(v)) => {
            t.elems.iter().zip(v).for_each(|(t, v)| counts(t, v, out));
        }
        (Type::Reference(r), v) => counts(&r.elem, v, out),
        (_, v) => {
            let mut flat = Vec::new();
            v.flat(&mut flat);
            out.push(flat.len());
        }
    }
}

fn walk(items: &[Item], path: &str, out: &mut Tables) {
    for item in items {
        let (ident, ty, expr) = match item {
            Item::Mod(m) => {
                if let Some((_, items)) = &m.content {
                    walk(items, &format!("{path}{}::", m.ident), out);
                }
                continue;
            }
            Item::Enum(e) => {
                let v = e.variants.iter().map(|v| v.ident.to_string()).collect();
                out.enums.insert(e.ident.to_string(), v);
                continue;
            }
            Item::Const(c) => (&c.ident, &c.ty, &c.expr),
            Item::Static(s) => (&s.ident, &s.ty, &s.expr),
            _ => continue,
        };
        let name = format!("{path}{ident}");
        let line = ident.span().start().line;
        match value(expr) {
            Ok(Value::Array(rows)) if !rows.is_empty() => {
                let mut types = Vec::new();
                leaves(ty, &mut types);
                let mut per = Vec::new();
                if let Some(t) = element(ty) {
                    counts(t, &rows[0], &mut per);
                }
                out.tables.push(Table {
                    name,
                    line,
                    rows,
                    types,
                    counts: per,
                });
            }
            Ok(_) => {}
            Err(why) if matches!(&**expr, Expr::Array(_) | Expr::Reference(_)) => {
                out.left.push(format!("{name} (line {line}): {why}"));
            }
            Err(_) => {}
        }
    }
}

pub fn read(src: &str) -> Result<Tables, syn::Error> {
    let file = syn::parse_file(src)?;
    let mut out = Tables {
        tables: Vec::new(),
        left: Vec::new(),
        enums: HashMap::new(),
    };
    walk(&file.items, "", &mut out);
    Ok(out)
}

impl Value {
    fn json(&self) -> String {
        match self {
            Value::Int(i) => i.to_string(),
            Value::Bool(b) => b.to_string(),
            Value::Text(s) | Value::Name(s) => crate::extract::json_str(s),
            Value::Array(v) | Value::Tuple(v) => {
                let v: Vec<String> = v.iter().map(Value::json).collect();
                format!("[{}]", v.join(","))
            }
        }
    }

    fn flat<'a>(&'a self, out: &mut Vec<&'a Value>) {
        match self {
            Value::Array(v) | Value::Tuple(v) => v.iter().for_each(|x| x.flat(out)),
            x => out.push(x),
        }
    }
}

/// `GC_InCB_Consonant`, `ZeroWidth` as the name of a constant; what all
/// variants begin with (`GC_`) is left out.
fn constants(variants: &[String]) -> Vec<String> {
    let first = variants.first().map_or("", String::as_str);
    let cut = first
        .find('_')
        .map(|i| &first[..=i])
        .filter(|p| variants.len() > 1 && variants.iter().all(|v| v.starts_with(p)))
        .map_or(0, str::len);
    let upper = |v: &str| {
        let mut o = String::new();
        let mut small = false;
        for c in v.chars() {
            if c.is_uppercase() && small && !v.contains('_') {
                o.push('_');
            }
            small = c.is_lowercase() || c.is_ascii_digit();
            o.extend(c.to_uppercase());
        }
        o
    };
    variants.iter().map(|v| upper(&v[cut..])).collect()
}

impl Table {
    pub fn json(&self) -> String {
        let rows: Vec<String> = self.rows.iter().map(Value::json).collect();
        format!("[{}]", rows.join(",\n"))
    }

    /// The rows as (from, to, kind) when they are ranges, each behind the
    /// one before it.
    fn ranges(&self) -> Option<Vec<(i128, i128, Option<&Value>)>> {
        let mut out: Vec<(i128, i128, Option<&Value>)> = Vec::new();
        for r in &self.rows {
            let Value::Tuple(r) = r else {
                return None;
            };
            let (Some(Value::Int(a)), Some(Value::Int(b)), true) =
                (r.first(), r.get(1), r.len() <= 3)
            else {
                return None;
            };
            if *a < 0 || a > b || out.last().is_some_and(|l| l.1 >= *a) {
                return None;
            }
            out.push((*a, *b, r.get(2)));
        }
        Some(out)
    }

    /// Rows that begin with a text: the same with a number there, and the
    /// texts.
    fn texts(&self) -> Option<(Table, Vec<Vec<u8>>)> {
        let mut keys = Vec::new();
        let mut rows = Vec::new();
        for (i, r) in self.rows.iter().enumerate() {
            let Value::Tuple(r) = r else {
                return None;
            };
            let Value::Text(k) = r.first()? else {
                return None;
            };
            keys.push(k.clone().into_bytes());
            let mut r = r.clone();
            r[0] = Value::Int(i as i128);
            rows.push(Value::Tuple(r));
        }
        let mut types = self.types.clone();
        types[0] = "u32".into();
        Some((
            Table {
                name: self.name.clone(),
                line: self.line,
                rows,
                types,
                counts: self.counts.clone(),
            },
            keys,
        ))
    }

    /// One line on what the table is.
    pub fn shape(&self) -> String {
        let n = self.rows.len();
        let t = self.types.join(", ");
        match self.ranges() {
            Some(r) if r[0].2.is_some() => format!("{n} ranges with a value ({t})"),
            Some(_) => format!("{n} ranges ({t})"),
            None => format!("{n} rows ({t})"),
        }
    }
}

impl Tables {
    pub fn find(&self, name: &str) -> Result<&Table, String> {
        let mut found = self
            .tables
            .iter()
            .filter(|t| t.name == name || t.name.rsplit("::").next() == Some(name));
        match (found.next(), found.next()) {
            (Some(t), None) => Ok(t),
            (Some(a), Some(b)) => Err(format!("{name} is {} and {}", a.name, b.name)),
            _ => Err(format!("there is no table {name}")),
        }
    }

    /// `A+B`: the numbers that are in one of several tables of ranges
    /// without a value.
    pub fn union(&self, names: &str) -> Result<Table, String> {
        let mut all = Vec::new();
        for n in names.split('+') {
            let t = self.find(n)?;
            match t.ranges() {
                Some(r) if r[0].2.is_none() => all.extend(r.into_iter().map(|r| (r.0, r.1))),
                _ => return Err(format!("{n} is no table of ranges without a value")),
            }
        }
        all.sort_unstable();
        let mut out: Vec<(i128, i128)> = Vec::new();
        for (a, b) in all {
            match out.last_mut() {
                Some(l) if a <= l.1 + 1 => l.1 = l.1.max(b),
                _ => out.push((a, b)),
            }
        }
        let first = self.find(names.split('+').next().unwrap_or(names))?;
        Ok(Table {
            name: names.replace('+', "` and `"),
            line: first.line,
            rows: out
                .iter()
                .map(|(a, b)| Value::Tuple(vec![Value::Int(*a), Value::Int(*b)]))
                .collect(),
            types: first.types.clone(),
            counts: first.counts.clone(),
        })
    }

    fn number(&self, ty: &str, v: &Value) -> Result<i128, String> {
        match v {
            Value::Int(i) => Ok(*i),
            Value::Bool(b) => Ok((*b).into()),
            Value::Name(n) => self
                .enums
                .get(ty)
                .and_then(|e| e.iter().position(|x| x == n))
                .map(|i| i as i128)
                .ok_or(format!(
                    "{n} is no variant of an enum of this file, and no number"
                )),
            _ => Err("a row holds text".into()),
        }
    }

    /// The type of a column and, for an enum, the constants for its variants.
    fn column(&self, ty: &str) -> Result<(String, Vec<String>), String> {
        if let Some(variants) = self.enums.get(ty) {
            let o = constants(variants).into_iter().enumerate();
            let o = o.map(|(i, name)| format!("    const {name}: u8 = {i};\n"));
            return Ok(("u8".into(), o.collect()));
        }
        Ok((
            match ty {
                "char" => "u32",
                "bool" => "u8",
                "u8" | "u16" | "u32" | "u64" | "usize" | "i8" | "i16" | "i32" | "i64" => ty,
                _ => return Err(format!("a row holds a {ty}")),
            }
            .into(),
            Vec::new(),
        ))
    }

    /// The unit for a table: of ranges, a row for every run of numbers with
    /// one value (`default` between them); of anything else, one array for
    /// each column.
    pub fn unit(&self, t: &Table, unit: &str, default: Option<&str>) -> Result<String, String> {
        if default == Some("by_key") {
            return match t.texts() {
                Some((rest, keys)) => self.columns(&rest, unit, true, Some(&keys)),
                None => self.columns(t, unit, true, None),
            };
        }
        let Some(ranges) = t.ranges() else {
            return self.columns(t, unit, false, None);
        };
        let ty = t.types.get(2).map_or("bool", String::as_str);
        let (kind, mut constants) = self.column(ty)?;
        let other = match (default, ranges[0].2) {
            (_, None) => 0,
            (Some(d), Some(_)) => match d.parse() {
                Ok(i) => i,
                Err(_) => self.number(ty, &Value::Name(d.to_string()))?,
            },
            (None, Some(_)) => {
                return Err("say what stands between the ranges: UNIT=TABLE:DEFAULT".into())
            }
        };
        let mut rows: Vec<(i128, i128)> = Vec::new();
        let mut put = |at: i128, k: i128| {
            if rows.last().is_none_or(|r| r.1 != k) {
                rows.push((at, k));
            }
        };
        let mut next = 0;
        for (a, b, k) in &ranges {
            if *a > next {
                put(next, other);
            }
            put(*a, k.map_or(Ok(1), |k| self.number(ty, k))?);
            next = b + 1;
        }
        let end = if t.types[0] == "char" {
            0x10FFFF
        } else {
            u32::MAX.into()
        };
        if next <= end {
            put(next, other);
        }
        if next > end + 1 {
            return Err("a range does not fit in 32 bits".into());
        }
        let list = |v: Vec<i128>| v.iter().map(i128::to_string).collect::<Vec<_>>().join(", ");
        let what = if ranges[0].2.is_some() {
            "which value each number has"
        } else {
            "which numbers are in a set (1) and which are not (0)"
        };
        let n = rows.len();
        let kinds = list(rows.iter().map(|r| r.1).collect());
        let starts = list(rows.iter().map(|r| r.0).collect());
        constants.push(format!("    const KINDS: [{kind}; {n}] = [{kinds}];\n"));
        constants.push(format!("    const STARTS: [u32; {n}] = [{starts}];\n"));
        constants.sort();
        Ok(RANGES
            .replace("@CONSTANTS", &constants.concat())
            .replace("@WHAT", what)
            .replace("@NAME", &t.name)
            .replace("@UNIT", unit)
            .replace("@KIND", &kind)
            .replace("@END", &end.to_string())
            .replace("@M", &(rows.len() - 1).to_string())
            .replace("@N", &rows.len().to_string()))
    }

    /// One array for each column. With `keyed` the first column is strictly
    /// rising, and `find` gives the row of a key. The keys may be `texts`;
    /// the first column then only numbers the rows.
    fn columns(
        &self,
        t: &Table,
        unit: &str,
        keyed: bool,
        texts: Option<&[Vec<u8>]>,
    ) -> Result<String, String> {
        // A row that is an array is that many rows; one that is a tuple is one.
        let mut flat = Vec::new();
        let mut per_row = 1;
        for r in &t.rows {
            let before = flat.len();
            r.flat(&mut flat);
            if matches!(r, Value::Tuple(_)) {
                if before > 0 && flat.len() - before != per_row {
                    return Err("rows that are not of one length".into());
                }
                per_row = flat.len() - before;
            }
        }
        // The type of each column.
        let cells: Vec<&String> = if matches!(t.rows[0], Value::Tuple(_)) {
            let pairs = t.types.iter().zip(&t.counts);
            pairs.flat_map(|(t, n)| vec![t; *n]).collect()
        } else {
            t.types.iter().collect()
        };
        if cells.len() != per_row {
            return Err("rows that are not of one shape".into());
        }
        let n = flat.len() / per_row;
        let mut head: Vec<String> = Vec::new();
        let mut body: Vec<(String, String)> = Vec::new();
        for c in 0..per_row {
            let ty = cells[c];
            let (kind, constants) = self.column(ty)?;
            head.extend(constants);
            let v: Result<Vec<String>, String> = (0..n)
                .map(|i| {
                    self.number(ty, flat[i * per_row + c])
                        .map(|x| x.to_string())
                })
                .collect();
            let (low, up) = if per_row == 1 {
                ("value".to_string(), "VALUES".to_string())
            } else {
                (format!("value_{c}"), format!("VALUES_{c}"))
            };
            head.push(format!(
                "    const {up}: [{kind}; {n}] = [{}];\n",
                v?.join(", ")
            ));
            for (part, name) in COLUMN.split("===\n").zip(["is_@LOW", "@LOW", "@LOW_at"]) {
                let fill = |s: &str| {
                    s.replace("@LOW", &low)
                        .replace("@UP", &up)
                        .replace("@KIND", &kind)
                        .replace("@N", &n.to_string())
                };
                body.push((fill(name), fill(part)));
            }
        }
        let mut what = String::new();
        if keyed {
            let key = match &cells[0][..] {
                "char" | "u8" | "u16" | "u32" => "u32",
                "u64" | "usize" => "u64",
                t => return Err(format!("a key of type {t}")),
            };
            let keys: Result<Vec<i128>, String> = (0..n)
                .map(|i| self.number(cells[0], flat[i * per_row]))
                .collect();
            let keys = keys?;
            if per_row < 2 || keys.windows(2).any(|w| w[0] >= w[1]) {
                return Err("the first column does not rise from row to row".into());
            }
            let size = texts.map_or(0, |t| t.iter().map(Vec::len).sum());
            let fill = |s: &str| {
                s.replace("@KEY", key)
                    .replace("@COUNT", &n.to_string())
                    .replace("@SIZE", &size.to_string())
            };
            let (parts, names) = match texts {
                None => (KEYED, KEYED_NAMES),
                Some(_) => (TEXTS, TEXTS_NAMES),
            };
            body.retain(|b| !b.0.ends_with("value_0") && b.0 != "value_0_at");
            body.extend(
                names
                    .split(' ')
                    .zip(parts.split("===\n"))
                    .map(|(n, p)| (n.to_string(), fill(p))),
            );
            head.retain(|h| !h.contains(" VALUES_0:"));
            let list = |v: Vec<String>| v.join(", ");
            if let Some(texts) = texts {
                if texts.windows(2).any(|w| w[0] >= w[1]) {
                    return Err("the first column does not rise from row to row".into());
                }
                let mut at = 0;
                let mut starts = vec![at.to_string()];
                for t in texts {
                    at += t.len();
                    starts.push(at.to_string());
                }
                let bytes = texts.concat().iter().map(u8::to_string).collect();
                head.push(format!(
                    "    const STARTS: [u32; {}] = [{}];\n",
                    n + 1,
                    list(starts)
                ));
                head.push(format!(
                    "    const TEXT: [u8; {size}] = [{}];\n",
                    list(bytes)
                ));
            } else {
                let keys = list(keys.iter().map(i128::to_string).collect());
                head.push(format!("    const KEYS: [{key}; {n}] = [{keys}];\n"));
            }
            what.push_str(", found by the first of each row");
        }
        head.sort();
        head.dedup();
        body.sort();
        let head = head.concat();
        let body: String = body.into_iter().map(|b| format!("\n{}", b.1)).collect();
        Ok(format!(
            "#[summary(\"The table `{}` of the origin{what}. `rust2bmb --tables` writes this unit. A contract names a value by `is_value`, whose body does not name the array, so that the proof of a caller does not have to read it\")]\nmod {unit} {{\n{head}{body}}}\n",
            t.name
        ))
    }
}

/// The functions that find a row by its key, each under its name.
const KEYED_NAMES: &str = "among find is_found is_key key_at row_of";
const KEYED: &str = "    #[summary(\"The last of the rows a..b whose key is not above c, by halves; a when there is none\")]
    spec fn among(c: @KEY, a: usize, b: usize) -> usize
        decreases b - a,
    {
        if b <= a || b - a <= 1 {
            a
        } else if KEYS[a + (b - a) / 2] <= c {
            among(c, a + (b - a) / 2, b)
        } else {
            among(c, a, a + (b - a) / 2)
        }
    }
===
    #[summary(\"The row with the key c\")]
    #[effects(pure)]
    #[uses(among, is_found, is_key, key_at, row_of)]
    fn find(c: @KEY) -> (r: Option<usize>)
        ensures is_found(r, c),
    {
        let mut a: usize = 0;
        let mut b: usize = @COUNT;
        while b - a > 1
            invariant a < b, b <= @COUNT, among(c, a, b) == among(c, 0, @COUNT),
            decreases b - a,
        {
            let m: usize = a + (b - a) / 2;
            if KEYS[m] <= c {
                a = m;
            } else {
                b = m;
            }
        }
        if KEYS[a] == c {
            Some(a)
        } else {
            None
        }
    }
===
    spec fn is_found(r: Option<usize>, c: @KEY) -> bool {
        match r {
            None => !is_key(c),
            Some(i) => is_key(c) && i == row_of(c) && i < @COUNT,
        }
    }
===
    #[summary(\"One of the rows has the key c\")]
    spec fn is_key(c: @KEY) -> bool {
        key_at(row_of(c)) == c
    }
===
    spec fn key_at(i: usize) -> @KEY {
        KEYS[i]
    }
===
    spec fn row_of(c: @KEY) -> usize {
        among(c, 0, @COUNT)
    }
";

/// The same where the keys are texts, which lie in one array end to end.
const TEXTS_NAMES: &str =
    "among find is_found is_key is_key_to is_up_to letter letter_at row_of same size size_at start start_at up_to";
const TEXTS: &str = "    #[summary(\"The last of the rows lo..hi whose key is not above a..b of s, by halves; lo when there is none\")]
    spec fn among(s: &[u8], a: usize, b: usize, lo: usize, hi: usize) -> usize
        decreases hi - lo,
    {
        if hi <= lo || hi - lo <= 1 {
            lo
        } else if is_up_to(lo + (hi - lo) / 2, s, a, b, 0) {
            among(s, a, b, lo + (hi - lo) / 2, hi)
        } else {
            among(s, a, b, lo, lo + (hi - lo) / 2)
        }
    }
===
    #[summary(\"The row whose key is a..b of s\")]
    #[effects(pure)]
    #[uses(among, is_found, row_of)]
    fn find(s: &[u8], a: usize, b: usize) -> (r: Option<usize>)
        requires a <= b, b <= s.len(),
        ensures is_found(r, s, a, b),
    {
        let mut lo: usize = 0;
        let mut hi: usize = @COUNT;
        while hi - lo > 1
            invariant lo < hi, hi <= @COUNT, among(s, a, b, lo, hi) == row_of(s, a, b),
            decreases hi - lo,
        {
            let m: usize = lo + (hi - lo) / 2;
            if up_to(m, s, a, b) {
                lo = m;
            } else {
                hi = m;
            }
        }
        if same(lo, s, a, b) {
            Some(lo)
        } else {
            None
        }
    }
===
    spec fn is_found(r: Option<usize>, s: &[u8], a: usize, b: usize) -> bool {
        match r {
            None => !is_key(row_of(s, a, b), s, a, b),
            Some(i) => i < @COUNT && i == row_of(s, a, b) && is_key(i, s, a, b),
        }
    }
===
    #[summary(\"The key of the row i is a..b of s\")]
    spec fn is_key(i: usize, s: &[u8], a: usize, b: usize) -> bool {
        size_at(i) == b - a && is_key_to(i, s, a, b)
    }
===
    spec fn is_key_to(i: usize, s: &[u8], a: usize, b: usize) -> bool {
        forall|j: usize| a <= j && j < b ==> letter_at(i, j - a) == #[trigger] s[j]
    }
===
    #[summary(\"The key of the row i, from its letter k on, is not above what is left of a..b of s\")]
    spec fn is_up_to(i: usize, s: &[u8], a: usize, b: usize, k: usize) -> bool
        decreases b - a - k,
    {
        if k >= size_at(i) {
            true
        } else if k >= b - a {
            false
        } else if letter_at(i, k) != s[a + k] {
            letter_at(i, k) < s[a + k]
        } else {
            is_up_to(i, s, a, b, k + 1)
        }
    }
===
    #[summary(\"The letter k of the key of the row i\")]
    #[effects(pure)]
    #[uses(letter_at)]
    fn letter(i: usize, k: usize) -> (r: u8)
        requires i < @COUNT, k < 4294967296,
        ensures r == letter_at(i, k),
    {
        let j: usize = start(i) as usize + k;
        if j < @SIZE {
            TEXT[j]
        } else {
            0
        }
    }
===
    spec fn letter_at(i: usize, k: usize) -> u8 {
        if start_at(i) + k < @SIZE {
            TEXT[start_at(i) + k]
        } else {
            0
        }
    }
===
    spec fn row_of(s: &[u8], a: usize, b: usize) -> usize {
        among(s, a, b, 0, @COUNT)
    }
===
    #[effects(pure)]
    #[uses(is_key, is_key_to)]
    fn same(i: usize, s: &[u8], a: usize, b: usize) -> (r: bool)
        requires i < @COUNT, a <= b, b <= s.len(),
        ensures r == is_key(i, s, a, b),
    {
        if size(i) != b - a {
            return false;
        }
        for j in a..b
            invariant size_at(i) == b - a, size_at(i) < 4294967296, is_key_to(i, s, a, j),
        {
            if letter(i, j - a) != s[j] {
                return false;
            }
        }
        true
    }
===
    #[summary(\"How many letters the key of the row i has\")]
    #[effects(pure)]
    #[uses(size_at)]
    fn size(i: usize) -> (r: usize)
        requires i < @COUNT,
        ensures r == size_at(i), r < 4294967296,
    {
        let a: u32 = start(i);
        let b: u32 = start(i + 1);
        if a <= b {
            (b - a) as usize
        } else {
            0
        }
    }
===
    spec fn size_at(i: usize) -> usize {
        if start_at(i) <= start_at(i + 1) {
            start_at(i + 1) - start_at(i)
        } else {
            0
        }
    }
===
    #[effects(pure)]
    #[uses(start_at)]
    fn start(i: usize) -> (r: u32)
        requires i <= @COUNT,
        ensures r == start_at(i),
    {
        STARTS[i]
    }
===
    spec fn start_at(i: usize) -> usize {
        STARTS[i]
    }
===
    #[effects(pure)]
    #[uses(is_up_to)]
    fn up_to(i: usize, s: &[u8], a: usize, b: usize) -> (r: bool)
        requires i < @COUNT, a <= b, b <= s.len(),
        ensures r == is_up_to(i, s, a, b, 0),
    {
        let n: usize = size(i);
        let mut k: usize = 0;
        while k < n && k < b - a
            invariant n == size_at(i), n < 4294967296, a <= b, b <= s.len(), is_up_to(i, s, a, b, k) == is_up_to(i, s, a, b, 0),
            decreases n - k,
        {
            let x: u8 = letter(i, k);
            if x != s[a + k] {
                return x < s[a + k];
            }
            k = k + 1;
        }
        k >= n
    }
";

/// The functions for a column: each is put where its name belongs.
const COLUMN: &str = "    spec fn is_@LOW(r: @KIND, i: usize) -> bool {
        r == @LOW_at(i)
    }
===
    #[effects(pure)]
    #[uses(is_@LOW, @LOW_at)]
    fn @LOW(i: usize) -> (r: @KIND)
        requires i < @N,
        ensures is_@LOW(r, i),
    {
        @UP[i]
    }
===
    spec fn @LOW_at(i: usize) -> @KIND {
        @UP[i]
    }
";

const RANGES: &str = r#"#[summary("The table `@NAME` of the origin: @WHAT. Each row holds the numbers from its start up to the next row's. `rust2bmb --tables` writes this unit. A contract names a row by `is_kind`, `is_last`, `is_of` or `is_start`, whose bodies do not name the arrays, so that the proof of a caller does not have to read them")]
mod @UNIT {
@CONSTANTS
    #[summary("The row that holds c, by halves of the rows a..b")]
    spec fn among(c: u32, a: usize, b: usize) -> usize
        decreases b - a,
    {
        if b <= a || b - a <= 1 {
            a
        } else if STARTS[a + (b - a) / 2] <= c {
            among(c, a + (b - a) / 2, b)
        } else {
            among(c, a, a + (b - a) / 2)
        }
    }

    #[summary("The last number of row i")]
    #[effects(pure)]
    #[uses(is_last, last)]
    fn end(i: usize) -> (r: u32)
        requires i < @N,
        ensures is_last(r, i),
    {
        if i == @M {
            return @END;
        }
        let n: u32 = STARTS[i + 1];
        if n == 0 {
            0
        } else {
            n - 1
        }
    }

    #[summary("The row that holds c")]
    #[effects(pure)]
    #[uses(among, holds, row_of)]
    fn find(c: u32) -> (r: usize)
        ensures holds(r, c), r == row_of(c),
    {
        let mut a: usize = 0;
        let mut b: usize = @N;
        while b - a > 1
            invariant a < b, b <= @N, STARTS[a] <= c, b < @N ==> c < STARTS[b], among(c, a, b) == among(c, 0, @N),
            decreases b - a,
        {
            let m: usize = a + (b - a) / 2;
            if STARTS[m] <= c {
                a = m;
            } else {
                b = m;
            }
        }
        a
    }

    spec fn holds(i: usize, c: u32) -> bool {
        i < @N && STARTS[i] <= c && (i < @M ==> c < STARTS[i + 1])
    }

    spec fn is_kind(r: @KIND, i: usize) -> bool {
        r == kind_at(i)
    }

    spec fn is_last(r: u32, i: usize) -> bool {
        r == last(i)
    }

    spec fn is_of(r: @KIND, c: u32) -> bool {
        r == kind_of(c)
    }

    spec fn is_start(r: u32, i: usize) -> bool {
        r == start_at(i)
    }

    #[effects(pure)]
    #[uses(is_kind, kind_at)]
    fn kind(i: usize) -> (r: @KIND)
        requires i < @N,
        ensures is_kind(r, i),
    {
        KINDS[i]
    }

    spec fn kind_at(i: usize) -> @KIND {
        KINDS[i]
    }

    spec fn kind_of(c: u32) -> @KIND {
        KINDS[row_of(c)]
    }

    spec fn last(i: usize) -> u32 {
        if i == @M {
            @END
        } else if STARTS[i + 1] == 0 {
            0
        } else {
            STARTS[i + 1] - 1
        }
    }

    #[summary("What c has")]
    #[effects(pure)]
    #[uses(holds, is_of, kind_of)]
    fn of(c: u32) -> (r: @KIND)
        ensures is_of(r, c),
    {
        KINDS[find(c)]
    }

    spec fn row_of(c: u32) -> usize {
        among(c, 0, @N)
    }

    #[effects(pure)]
    #[uses(is_start, start_at)]
    fn start(i: usize) -> (r: u32)
        requires i < @N,
        ensures is_start(r, i),
    {
        STARTS[i]
    }

    spec fn start_at(i: usize) -> u32 {
        STARTS[i]
    }
}
"#;
