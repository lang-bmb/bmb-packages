// What the origin gives for an archive, in the form of `tests/driver.bmb`
// with the argument `plain`: `reference FILE..` prints for each file its
// entries and `ok` or `-`, and after `hex` the archives are the lines of the
// standard input, in the driver's form, with the data in hexadecimal.
use std::io::{Cursor, Read};

fn hex(v: &[u8]) -> String {
    v.iter().map(|b| format!("{b:02x}")).collect()
}

fn unpack(line: &str) -> Vec<u8> {
    let mut v = Vec::new();
    for p in line.split(' ').filter(|p| !p.is_empty()) {
        if let Some(n) = p.strip_prefix('z') {
            v.resize(v.len() + n.parse::<usize>().unwrap(), 0);
        } else if let Some(n) = p.strip_prefix('y') {
            v.resize(v.len() + n.parse::<usize>().unwrap(), 121);
        } else {
            v.extend((0..p.len() / 2).map(|i| u8::from_str_radix(&p[2 * i..2 * i + 2], 16).unwrap()));
        }
    }
    v
}

fn show(data: Vec<u8>, whole: bool) -> String {
    let Ok(mut a) = zip::ZipArchive::new(Cursor::new(data)) else {
        return "-".into();
    };
    let mut out = String::new();
    for i in 0..a.len() {
        let (name, method, crc, size) = match a.by_index_raw(i) {
            Ok(f) => {
                #[allow(deprecated)]
                let m = f.compression().to_u16();
                (hex(f.name_raw()), m, f.crc32(), f.size())
            }
            Err(_) => {
                out.push_str("?\n");
                continue;
            }
        };
        let mut v = Vec::new();
        let got = match a.by_index(i) {
            Ok(mut f) => f.read_to_end(&mut v).is_ok() && v.len() as u64 == size,
            Err(_) => false,
        };
        let said = if !got { "-".into() } else if whole { hex(&v) } else { "ok".into() };
        out.push_str(&format!("{name} {method} {crc} {size} {said}\n"));
    }
    out + "end"
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().is_some_and(|a| a == "hex") {
        for line in std::io::stdin().lines() {
            println!("{}", show(unpack(&line.unwrap()), true).replace('\n', "\\n"));
        }
        return;
    }
    for f in &args {
        println!("== {f}\n{}", show(std::fs::read(f).unwrap(), false));
    }
}
