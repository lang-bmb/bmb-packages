//! The answers of the crate qrcodegen to the questions of `driver.bmb`, drawn
//! here: `reference SEED N MAX` prints N cases `args|stdin|stdout`, texts of
//! up to MAX bytes. `reference SEED N MAX QR DIR` runs the program QR on N
//! texts, has the crate png read each file that it writes in DIR, and counts
//! the pictures and the printed codes that are the same.
use qrcodegen::{QrCode, QrCodeEcc};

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

/// The squares with four light ones around them, true where it is dark.
fn squares(t: &str, level: usize) -> Option<(usize, Vec<bool>)> {
    let e = [
        QrCodeEcc::Low,
        QrCodeEcc::Medium,
        QrCodeEcc::Quartile,
        QrCodeEcc::High,
    ];
    let q = QrCode::encode_text(t, e[level]).ok()?;
    let w = q.size() + 8;
    Some((
        w as usize,
        (0..w * w)
            .map(|i| q.get_module(i % w - 4, i / w - 4))
            .collect(),
    ))
}

fn drawn(w: usize, s: &[bool], end: char) -> String {
    let mut out = String::new();
    for two in s.chunks(2 * w) {
        for x in 0..w {
            let low = two.get(w + x).copied().unwrap_or(true);
            out.push([['█', '▀'], ['▄', ' ']][two[x] as usize][low as usize]);
        }
        out.push(end);
    }
    out
}

fn pixels(w: usize, s: &[bool], k: usize) -> Vec<u8> {
    let n = w * k;
    (0..n * n)
        .map(|i| if s[i / n / k * w + i % n / k] { 0 } else { 255 })
        .collect()
}

fn answer(t: &str, level: usize) -> String {
    let Some((w, s)) = squares(t, level) else {
        return "none".into();
    };
    let mut out = drawn(w, &s, '/');
    for run in pixels(w, &s, level.max(1)).chunk_by(|a, b| a == b) {
        out += &format!("{}{}", run.len(), if run[0] == 0 { 'd' } else { 'l' });
    }
    out
}

fn read(f: &std::path::Path) -> (usize, Vec<u8>) {
    let d = png::Decoder::new(std::io::BufReader::new(std::fs::File::open(f).unwrap()));
    let mut r = d.read_info().unwrap();
    let mut v = vec![0; r.output_buffer_size().unwrap()];
    r.next_frame(&mut v).unwrap();
    (r.info().width as usize, v)
}

/// Whether the program QR prints and writes the code of the text.
fn right(qr: &str, dir: &str, t: &str, level: usize) -> bool {
    let l = ["L", "M", "Q", "H"][level];
    let f = std::path::Path::new(dir).join("code.png");
    let _ = std::fs::remove_file(&f);
    let said = std::process::Command::new(qr)
        .args(["-l", l, t])
        .output()
        .unwrap();
    let wrote = std::process::Command::new(qr)
        .args(["-l", l, t])
        .arg(&f)
        .output()
        .unwrap();
    match squares(t, level) {
        None => said.status.code() == Some(2) && wrote.status.code() == Some(2) && !f.exists(),
        Some((w, s)) => {
            said.stdout == drawn(w, &s, '\n').as_bytes() && read(&f) == (8 * w, pixels(w, &s, 8))
        }
    }
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let [seed, n, max] = [1, 2, 3].map(|i| a[i].parse::<u64>().unwrap());
    let mut r = Rng(seed * 2654435769 + 1);
    let marks: Vec<char> = "0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ $%*+-./:abcdefg~가각힣é"
        .chars()
        .collect();
    let mut same = 0;
    for k in 0..n {
        let m = [10, 45, marks.len() as u64][k as usize % 3];
        let t: String = (0..1 + r.next(max))
            .map(|_| marks[r.next(m) as usize])
            .collect();
        let l = r.next(4) as usize;
        if a.len() > 5 {
            same += right(&a[4], &a[5], &t, l) as u64;
        } else {
            println!("{l}|{}|{}", hex(t.as_bytes()), answer(&t, l));
        }
    }
    if a.len() > 5 {
        println!("{same} of {n} are the same");
    }
}
