//! Writes `reference.txt`: lines and what the origin says of each, in gotgan's format
//! `ARGS|STDIN|STDOUT`. The argument is what the lines are: `r` dates as text, `w` seconds.
//! With an argument it answers the lines of its input; with `many N` it writes N texts to read.
use httpdate::*;
use std::io::Read;
use std::time::{Duration, UNIX_EPOCH};

const END: u64 = 253402300800;
const DAYS: [&str; 7] = ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"];
const MONTHS: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];

fn written(t: u64) -> String {
    if t >= END { "-".into() } else { fmt_http_date(UNIX_EPOCH + Duration::from_secs(t)) }
}

fn answer(mode: &str, l: &str) -> String {
    if mode == "w" {
        return written(l.parse().unwrap());
    }
    match parse_http_date(l) {
        Ok(t) => {
            let t = t.duration_since(UNIX_EPOCH).unwrap().as_secs();
            format!("{t},{}", written(t))
        }
        Err(_) => "-".into(),
    }
}

fn escaped(t: &str) -> String {
    t.bytes()
        .map(|c| match c {
            b'\\' => "\\\\".to_string(),
            b'\n' => "\\n".to_string(),
            b' '..=b'~' if c != b'|' => (c as char).to_string(),
            _ => format!("\\x{c:02x}"),
        })
        .collect()
}

struct Dice(u64);
impl Dice {
    fn to(&mut self, n: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 % n
    }
    fn of<'a>(&mut self, a: &[&'a str]) -> &'a str {
        a[self.to(a.len() as u64) as usize]
    }
}

/// The date of `t` in one of the three forms.
fn form(t: u64, k: u64) -> String {
    let x = written(t);
    let (w, d, m, y, c) = (&x[..3], &x[5..7], &x[8..11], &x[12..16], &x[17..25]);
    match k {
        0 => x.clone(),
        1 => format!("{}, {d}-{m}-{} {c} GMT", DAYS.iter().find(|a| a.starts_with(w)).unwrap(), &y[2..]),
        2 => format!("{w} {m} {:>2} {c} {y}", d.trim_start_matches('0')),
        _ => format!("{w} {m} {d} {c} {y}"),
    }
}

/// One byte changed, taken out or put in, or two bytes in each other's place.
fn spoilt(d: &mut Dice, t: &str) -> String {
    let with = ["0", "1", "3", "6", "9", ":", "/", " ", ",", "-", "J", "y", "G", "T", "\t", "é"];
    let i = d.to(t.len() as u64) as usize;
    let c = d.of(&with);
    let rest = &t[i + 1..];
    match d.to(4) {
        0 => format!("{}{rest}", &t[..i]),
        1 => format!("{}{c}{}", &t[..i], &t[i..]),
        2 if !rest.is_empty() => format!("{}{}{}{}", &t[..i], &rest[..1], &t[i..i + 1], &rest[1..]),
        _ => format!("{}{c}{rest}", &t[..i]),
    }
}

/// A text with every part drawn by itself, so that it is often no date or falls on another day.
fn drawn(d: &mut Dice) -> String {
    let w = d.of(&DAYS);
    let m = d.of(&MONTHS);
    let y = [1969, 1970, 1999, 2000, 2024, 2100, 9999, d.to(10000)][d.to(8) as usize];
    let day = [0, 1, 28, 29, 30, 31, 32, 1 + d.to(28)][d.to(8) as usize];
    let c = format!("{:02}:{:02}:{:02}", d.to(25), d.to(61), d.to(61));
    match d.to(3) {
        0 => format!("{}, {day:02} {m} {y:04} {c} GMT", &w[..3]),
        1 => format!("{w}, {day:02}-{m}-{:02} {c} GMT", y % 100),
        _ => format!("{} {m} {day:2} {c} {y:04}", &w[..3]),
    }
}

fn text(d: &mut Dice) -> String {
    let below = [END, 4102444800, 200000][d.to(3) as usize];
    let t = d.to(below);
    let k = d.to(4);
    let x = form(t, k);
    match d.to(6) {
        0 | 1 => x,
        2 | 3 => spoilt(d, &x),
        4 => format!("{}{x}{}", d.of(&["", " ", "\t ", "\r", "\x0b", "\x0c", "\x1c", "\u{a0}"]), d.of(&["", " ", "  ", "\r", "\x00", "\x1f"])),
        _ => drawn(d),
    }
}

/// Every day of the week on the days around the ends of the months of some years.
fn ends() -> Vec<String> {
    let mut all = Vec::new();
    for y in [1970, 2000, 2023, 2100] {
        for m in MONTHS {
            for day in [0, 1, 28, 29, 30, 31, 32] {
                for w in DAYS {
                    all.push(format!("{}, {day:02} {m} {y} 12:00:00 GMT", &w[..3]));
                }
            }
        }
    }
    all
}

fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    let args: Vec<String> = std::env::args().collect();
    let mut d = Dice(0x2545f4914f6cdd1d);
    if args.len() == 3 {
        d.0 ^= args[2].parse::<u64>().unwrap() << 32;
        for _ in 0..args[2].parse().unwrap() {
            println!("{}", text(&mut d));
        }
        return;
    }
    if args.len() == 2 {
        let mut s = String::new();
        std::io::stdin().read_to_string(&mut s).unwrap();
        let mut out = String::new();
        for l in s.split_terminator('\n') {
            out += &answer(&args[1], l);
            out.push('\n');
        }
        print!("{out}");
        return;
    }
    let mut reads: Vec<String> = [
        "", " ", "Sun, 06 Nov 1994 08:49:37 GMT", "Sunday, 06-Nov-94 08:49:37 GMT", "Sun Nov  6 08:49:37 1994",
        "Sun, 02 Oct 2016 14:44:11 GMT", "Sun Nov 10 08:00:00 1000", "Sun Nov 10 08*00:00 2000", "Sunday, 06-Nov-94 08+49:37 GMT",
        "Thu, 01 Jan 1970 00:00:00 GMT", "Thu, 01 Jan 1970 01:00:00 GMT", "Fri, 02 Jan 1970 01:00:00 GMT", "Sun, 01 Feb 1970 01:00:00 GMT",
        "Tue, 03 Mar 1970 01:00:00 GMT", "Wed, 03 Mar 1971 01:00:05 GMT", "Mon, 30 Aug 1971 01:00:05 GMT", "Mon, 08 Nov 1971 01:00:05 GMT",
        "Fri, 26 Mar 1999 01:00:05 GMT", "Sun, 07 Nov 1994 08:48:37 GMT", "sun, 06 Nov 1994 08:49:37 GMT", "Sun, 06 Nov 1994 08:49:37 UTC",
        "Sun, 06 Nov 1994 08:49:60 GMT", "Fri, 31 Dec 9999 23:59:59 GMT", "Sun Nov 06 08:49:37 1994", "Sun Nov 0  08:49:37 1994", "Sunday, 06-Nov-94X08:49:37 GMT", "Sunday, 06-Nov-94\t08:49:37 GMT",
    ]
    .map(String::from)
    .to_vec();
    reads.extend(ends());
    for y in 0..100 {
        for w in DAYS {
            reads.push(format!("{w}, 01-Mar-{y:02} 00:00:00 GMT"));
        }
    }
    for _ in 0..4000 {
        reads.push(text(&mut d));
    }
    let mut writes = vec![0, 1, 59, 60, 86399, 86400, 1475419451, 784111777, END - 1, END, u64::MAX];
    for day in 0..400 {
        writes.push(86400 * (day * 3667 % 2932897) + 86399);
    }
    for _ in 0..600 {
        writes.push(d.to(END));
    }
    println!("# Written by tests/reference with the origin, httpdate 1.0.4.");
    let writes: Vec<String> = writes.iter().map(u64::to_string).collect();
    for (mode, all) in [("r", reads), ("w", writes)] {
        for part in all.chunks(50) {
            let (mut asked, mut said) = (String::new(), String::new());
            for l in part {
                asked += &format!("{}\\n", escaped(l));
                said += &format!("{}\\n", escaped(&answer(mode, l)));
            }
            println!("{mode}|{asked}|{said}");
        }
    }
}
