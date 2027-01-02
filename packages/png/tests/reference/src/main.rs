//! The answers of the crate png to the questions of `driver.bmb`.
//! `reference SEED N` prints N cases `args|stdin|stdout`; `reference` alone
//! reads files in hexadecimal, one on a line, and answers each.
use std::io::{BufRead, Cursor, Read};

struct Rng(u64);

impl Rng {
    fn next(&mut self, n: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) % n
    }
}

fn hex(d: &[u8]) -> String {
    d.iter().map(|b| format!("{b:02x}")).collect()
}

fn unhex(s: &str) -> Vec<u8> {
    (0..s.len() / 2).map(|i| u8::from_str_radix(&s[2 * i..2 * i + 2], 16).unwrap()).collect()
}

fn read(s: &[u8]) -> String {
    let mut d = png::Decoder::new(Cursor::new(s));
    d.set_transformations(png::Transformations::IDENTITY);
    let mut r = match d.read_info() {
        Ok(r) => r,
        Err(_) => return "none".into(),
    };
    let (w, h, b, c) = {
        let i = r.info();
        (i.width, i.height, i.bit_depth as u8, i.color_type as u8)
    };
    let mut v = vec![0; r.output_buffer_size().unwrap()];
    match r.next_frame(&mut v).and_then(|_| r.finish()) {
        Ok(()) => format!("{w} {h} {b} {c} {}", hex(&v)),
        Err(_) => "none".into(),
    }
}

fn write(w: u32, h: u32, b: u8, c: u8, f: png::Filter, d: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut e = png::Encoder::new(&mut out, w, h);
    e.set_color(png::ColorType::from_u8(c).unwrap());
    e.set_depth(png::BitDepth::from_u8(b).unwrap());
    if c == 3 {
        e.set_palette(vec![7u8; 768]);
    }
    e.set_filter(f);
    let mut q = e.write_header().unwrap();
    q.write_image_data(d).unwrap();
    q.finish().unwrap();
    out
}

fn lines(s: &[u8]) -> Vec<u8> {
    let (mut i, mut z) = (8, Vec::new());
    while i + 12 <= s.len() {
        let n = u32::from_be_bytes(s[i..i + 4].try_into().unwrap()) as usize;
        if &s[i + 4..i + 8] == b"IDAT" {
            z.extend_from_slice(&s[i + 8..i + 8 + n]);
        }
        i += 12 + n;
    }
    let mut v = Vec::new();
    flate2::read::ZlibDecoder::new(&z[..]).read_to_end(&mut v).unwrap();
    v
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    if a.len() < 3 {
        for l in std::io::stdin().lock().lines() {
            println!("{}", read(&unhex(&l.unwrap())));
        }
        return;
    }
    let mut r = Rng(a[1].parse::<u64>().unwrap() * 2654435769 + 1);
    let kinds = [(0, 1), (0, 2), (0, 4), (0, 8), (0, 16), (2, 8), (2, 16), (3, 1), (3, 2), (3, 4), (3, 8), (4, 8), (4, 16), (6, 8), (6, 16)];
    let filters = [png::Filter::NoFilter, png::Filter::Sub, png::Filter::Up, png::Filter::Avg, png::Filter::Paeth, png::Filter::Adaptive];
    for k in 0..a[2].parse::<usize>().unwrap() {
        let (c, b) = kinds[k % kinds.len()];
        let (w, h) = (1 + r.next(9) as u32, 1 + r.next(6) as u32);
        let n = match c { 2 => 3, 4 => 2, 6 => 4, _ => 1 } * b as usize;
        let m = (w as usize * n + 7) / 8 * h as usize;
        let t = r.next(4);
        let d: Vec<u8> = (0..m).map(|i| match t { 0 => r.next(256) as u8, 1 => (i * 3) as u8, 2 => r.next(3) as u8, _ => (i / 7 * 40) as u8 }).collect();
        if k % 2 == 0 {
            let mut s = write(w, h, b, c, filters[r.next(6) as usize], &d);
            if r.next(4) == 0 {
                let i = r.next(s.len() as u64) as usize;
                s[i] ^= 1 << r.next(8);
            }
            println!("read|{}|{}", hex(&s), read(&s));
        } else {
            println!("write {w} {h} {b} {c}|{}|{}", hex(&d), hex(&lines(&write(w, h, b, c, png::Filter::Adaptive, &d))));
        }
    }
}
