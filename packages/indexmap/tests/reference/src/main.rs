//! Writes `reference.txt`: runs of operations on the origin's `IndexMap`,
//! the answer of each and the entries at the end, in gotgan's format `ARGS|STDIN|STDOUT`.
//! `driver.bmb` reads the same operations: 0 insert, 1 swap_remove, 2 get, 3 get_index_of, 4 contains_key.
use indexmap::IndexMap;
use std::{fmt::Display, hash::Hash};

fn show(out: &mut String, r: Option<u64>) {
    match r {
        None => out.push_str("- "),
        Some(v) => out.push_str(&format!("{v} ")),
    }
}

/// `word` is the argument of the driver: `text` for keys that are texts.
fn case<K: Hash + Eq + Display>(word: &str, key: fn(u64) -> K, ops: &[(u64, u64, u64)]) {
    let mut m: IndexMap<K, u64> = IndexMap::new();
    let (mut input, mut out) = (String::new(), String::new());
    for &(op, k, v) in ops {
        input.push_str(&format!("{op} {k} {v} "));
        show(&mut out, match op {
            0 => m.insert(key(k), v),
            1 => m.swap_remove(&key(k)),
            2 => m.get(&key(k)).copied(),
            3 => m.get_index_of(&key(k)).map(|i| i as u64),
            _ => Some(m.contains_key(&key(k)) as u64),
        });
    }
    out.push_str("\\n");
    for (k, v) in &m {
        out.push_str(&format!("{k} "));
        show(&mut out, Some(*v));
    }
    println!("{word}|{input}|{out}");
}

/// The sequences of the origin's own tests (`src/map/tests.rs`: `it_works`, `insert`,
/// `insert_2`, `insert_order`, `remove`, `remove_to_empty`, `swap_remove_index`), with
/// numbers and with texts as keys.
fn origin() {
    let order = [0, 4, 2, 12, 8, 7, 11, 5, 3, 17, 19, 22, 23];
    let put = |ks: &[u64], by: u64| ks.iter().map(|&k| (0, k, k * by)).collect::<Vec<_>>();
    let ask = |op: u64, ks: &[u64]| ks.iter().map(|&k| (op, k, 0)).collect::<Vec<_>>();
    let mut all = vec![vec![(0, 1, 0), (0, 1, 0), (2, 1, 0)]];
    let insert = [0, 4, 2, 12, 8, 7, 11, 5];
    all.push(insert.iter().flat_map(|&k| [(0, k, k), (2, k, 0)]).chain(ask(2, &[1, 3, 6, 9, 10])).collect());
    let many: Vec<u64> = (0..16).chain(128..267).collect();
    all.push([put(&many, 1), ask(3, &many)].concat());
    all.push([put(&order, 0), ask(3, &order)].concat());
    all.push([put(&order, 1), ask(1, &[99, 77]), ask(3, &[4]), ask(1, &[4, 12, 8, 7]), ask(4, &order)].concat());
    all.push([put(&[0, 4, 5], 1), ask(1, &[5, 4, 0]), ask(4, &[0])].concat());
    let (mut left, mut gone) = (order.to_vec(), Vec::new());
    for at in [3, 3, 10, 4, 5, 4, 3, 0, 1] {
        gone.push(left.swap_remove(at));
    }
    all.push([put(&order, 2), ask(1, &gone)].concat());
    for ops in &all {
        case("", |k| k, ops);
        case("text", |k| k.to_string(), ops);
    }
}

fn main() {
    origin();
    let mut x = 88172645463325252u64;
    let mut next = || {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        x
    };
    // Few keys, so that they meet again, up to the whole range; the last
    // kind steps by a power of two, which share the low bits.
    for i in 0..400u64 {
        let len = next() % (if i % 40 == 39 { 3000 } else { 80 });
        let ops: Vec<_> = (0..len)
            .map(|_| {
                let k = next();
                let k = match i % 5 {
                    0 => k % 4,
                    1 => k % 16,
                    2 => k % 256,
                    3 => (k % 64) << 32,
                    _ => if k % 2 == 0 { k } else { u64::MAX - k % 8 },
                };
                ([0, 0, 0, 1, 1, 2, 3, 4][(next() % 8) as usize], k, next() % 1000)
            })
            .collect();
        if i % 4 == 3 {
            case("text", |k| k.to_string(), &ops);
        } else {
            case("", |k| k, &ops);
        }
    }
}
