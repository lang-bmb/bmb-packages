use std::collections::BTreeMap;
use std::io::{Read, Write};
use unicode_normalization::{char::*, UnicodeNormalization};

/// What the origin says of every code point and of every pair that may compose, as Rust source for `rust2bmb --tables`.
fn tables() -> String {
    let all = || (0..0x110000u32).filter_map(char::from_u32);
    let mut o = String::from("const CLASSES: &[(char, char, u8)] = &[\n");
    for c in all().filter(|c| canonical_combining_class(*c) != 0) {
        o += &format!("({0}, {0}, {1}), ", c as u32, canonical_combining_class(c));
    }
    // (c, where the canonical letters begin, how many; the same for the compatible ones); 0 letters: it stands for itself.
    let mut pool: Vec<u32> = Vec::new();
    let mut seen: BTreeMap<Vec<u32>, usize> = BTreeMap::new();
    let mut pairs: BTreeMap<u64, u32> = BTreeMap::new();
    o += "];\nconst PARTS: &[(char, u16, u8, u16, u8)] = &[\n";
    for c in all().filter(|c| !('\u{ac00}'..='\u{d7a3}').contains(c)) {
        let mut row = format!("({}", c as u32);
        let mut any = false;
        for compatible in [false, true] {
            let mut v: Vec<u32> = Vec::new();
            if compatible {
                decompose_compatible(c, |d| v.push(d as u32));
            } else {
                decompose_canonical(c, |d| v.push(d as u32));
            }
            if v == [c as u32] {
                row += ", 0, 0";
                continue;
            }
            any = true;
            let at = *seen.entry(v.clone()).or_insert_with(|| {
                pool.extend(&v);
                pool.len() - v.len()
            });
            row += &format!(", {at}, {}", v.len());
            // A pair composes only to a letter that it is the canonical form of: the last one of it, and what the others compose to.
            if !compatible && v.len() > 1 {
                let last = char::from_u32(v[v.len() - 1]).unwrap();
                let first: String = v[..v.len() - 1]
                    .iter()
                    .map(|d| char::from_u32(*d).unwrap())
                    .collect();
                for first in [first.chars().last().unwrap(), first.nfc().last().unwrap()] {
                    if let Some(r) = compose(first, last) {
                        pairs.insert((first as u64) << 32 | last as u64, r as u32);
                    }
                }
            }
        }
        if any {
            o += &(row + "), ");
        }
    }
    let list = |v: Vec<String>| v.join(", ");
    o += &format!(
        "];\nconst LETTERS: &[char] = &[{}];\n",
        list(pool.iter().map(u32::to_string).collect())
    );
    o += &format!(
        "const PAIRS: &[(u64, char)] = &[{}];\n",
        list(pairs.iter().map(|(k, v)| format!("({k}, {v})")).collect())
    );
    o
}

fn forms(o: &mut String, t: &str) {
    for r in [
        t.nfc().collect::<String>(),
        t.nfd().collect(),
        t.nfkc().collect(),
        t.nfkd().collect(),
    ] {
        *o += &(r + "\u{1f}");
    }
    o.push('\n');
}

// Answers as `tests/driver.bmb` does.
fn main() {
    let mut s = String::new();
    std::io::stdin().read_to_string(&mut s).unwrap();
    let mut o = String::new();
    if s == "tables" {
        o = tables();
    }
    if s == "all" {
        for c in 0..0x110000u32 {
            forms(&mut o, &char::from_u32(c).unwrap_or('\u{fffd}').to_string());
        }
    }
    for t in s.split_inclusive('\u{1e}') {
        if let Some(t) = t.strip_suffix('\u{1e}') {
            forms(&mut o, t);
        }
    }
    std::io::stdout().write_all(o.as_bytes()).unwrap();
}
