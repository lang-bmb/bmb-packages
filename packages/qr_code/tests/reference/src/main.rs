//! The answers of the crate qrcodegen to the questions of `driver.bmb`:
//! `reference SEED N MAX` prints N cases `args|stdin|stdout`, texts of up to
//! MAX bytes.
use qrcodegen::{QrCode, QrCodeEcc, QrSegment};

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

fn answer(t: &[u8], level: usize) -> String {
    let e = [
        QrCodeEcc::Low,
        QrCodeEcc::Medium,
        QrCodeEcc::Quartile,
        QrCodeEcc::High,
    ];
    let segs = match std::str::from_utf8(t) {
        Ok(s) => QrSegment::make_segments(s),
        Err(_) => vec![QrSegment::make_bytes(t)],
    };
    match QrCode::encode_segments(&segs, e[level]) {
        Err(_) => "none".into(),
        Ok(q) => {
            let l = e
                .iter()
                .position(|x| *x == q.error_correction_level())
                .unwrap();
            let bits: Vec<bool> = (0..q.size())
                .flat_map(|y| (0..q.size()).map(move |x| (x, y)))
                .map(|(x, y)| q.get_module(x, y))
                .collect();
            let d: Vec<u8> = bits
                .chunks(8)
                .map(|c| {
                    c.iter()
                        .enumerate()
                        .map(|(i, b)| (*b as u8) << (7 - i))
                        .sum()
                })
                .collect();
            format!(
                "{} {} {} {}",
                q.version().value(),
                l,
                q.mask().value(),
                hex(&d)
            )
        }
    }
}

fn main() {
    let a: Vec<u64> = std::env::args()
        .skip(1)
        .map(|x| x.parse().unwrap())
        .collect();
    let mut r = Rng(a[0] * 2654435769 + 1);
    let letters = b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ $%*+-./:";
    for k in 0..a[1] {
        let n = if k % 7 == 0 {
            k / 7 % 12
        } else {
            r.next(a[2] + 1)
        };
        let t: Vec<u8> = match k % 4 {
            0 => (0..n).map(|_| b'0' + r.next(10) as u8).collect(),
            1 => (0..n).map(|_| letters[r.next(45) as usize]).collect(),
            2 => (0..n).map(|_| 32 + r.next(95) as u8).collect(),
            _ => (0..n).map(|_| r.next(256) as u8).collect(),
        };
        let l = r.next(4) as usize;
        println!("{l}|{}|{}", hex(&t), answer(&t, l));
    }
    // Beside the 45 letters and the digits, each sign next to one of them.
    for (k, c) in b"!#&'(),;<=?@[^_`{/:".iter().enumerate() {
        for t in [vec![b'A', *c, b'B'], vec![b'1', *c, b'2']] {
            println!("{}|{}|{}", k % 4, hex(&t), answer(&t, k % 4));
        }
    }
}
