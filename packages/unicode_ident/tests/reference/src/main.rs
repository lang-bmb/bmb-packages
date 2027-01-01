// Writes `tests/reference.txt`: every character, asked of the origin.
// `time` instead measures both questions over the characters of a text on standard input.
use std::io::Read;

fn main() {
    if std::env::args().nth(1).as_deref() == Some("time") {
        let mut s = String::new();
        std::io::stdin().read_to_string(&mut s).unwrap();
        let (mut best, mut n) = (f64::MAX, 0usize);
        for _ in 0..9 {
            let t = std::time::Instant::now();
            n = s.chars().filter(|c| unicode_ident::is_xid_start(*c)).count() + s.chars().filter(|c| unicode_ident::is_xid_continue(*c)).count();
            best = best.min(t.elapsed().as_secs_f64());
        }
        println!("{n} {:.2} ns a question", best * 1e9 / 2.0 / s.chars().count() as f64);
        return;
    }
    for (name, f) in [("start", unicode_ident::is_xid_start as fn(char) -> bool), ("continue", unicode_ident::is_xid_continue)] {
        for p in 0..17u32 {
            let mut parts: Vec<(u32, u32)> = Vec::new();
            for n in p * 65536..(p + 1) * 65536 {
                if char::from_u32(n).is_some_and(f) {
                    match parts.last_mut() {
                        Some(x) if x.1 + 1 == n => x.1 = n,
                        _ => parts.push((n, n)),
                    }
                }
            }
            let shown: Vec<String> = parts.iter().map(|x| format!("{}-{}", x.0, x.1)).collect();
            println!("{name} {p}||{}", shown.join(" "));
        }
    }
}
