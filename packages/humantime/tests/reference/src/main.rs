//! Writes `reference.txt`: lines of text and what the origin says of each, in gotgan's format
//! `ARGS|STDIN|STDOUT`. The argument is what the lines are: `t` moments, `l` moments read loosely, `s`
//! lengths of time, `w` seconds and nanoseconds. With an argument it answers the lines of its input.
use humantime::*;
use std::io::Read;
use std::time::{Duration, UNIX_EPOCH};

fn moment(out: &mut String, d: Duration) {
    use std::fmt::Write;
    let t = UNIX_EPOCH + d;
    for f in [format_rfc3339(t), format_rfc3339_seconds(t), format_rfc3339_millis(t), format_rfc3339_micros(t), format_rfc3339_nanos(t)] {
        let mut x = String::new();
        out.push(',');
        out.push_str(if write!(x, "{f}").is_ok() { &x } else { "-" });
    }
}

fn answer(mode: &str, l: &str) -> String {
    let mut out = String::new();
    match mode {
        "s" => match std::panic::catch_unwind(|| parse_duration(l)) {
            Ok(Ok(d)) => out += &format!("{} {},{}", d.as_secs(), d.subsec_nanos(), format_duration(d)),
            Ok(Err(_)) => out.push('-'),
            Err(_) => out += "panic",
        },
        "w" => {
            let (a, b) = l.split_once(' ').unwrap();
            let d = Duration::new(a.parse().unwrap(), b.parse().unwrap());
            if d.as_secs() > i64::MAX as u64 {
                out += ",-,-,-,-,-" // more than a `SystemTime` holds
            } else {
                moment(&mut out, d)
            }
            out += &format!(",{}", format_duration(d));
        }
        m => match if m == "l" { parse_rfc3339_weak(l) } else { parse_rfc3339(l) } {
            Ok(t) => {
                let d = t.duration_since(UNIX_EPOCH).unwrap();
                out += &format!("{} {}", d.as_secs(), d.subsec_nanos());
                moment(&mut out, d);
            }
            Err(_) => out.push('-'),
        },
    }
    out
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

/// One byte changed, taken out or put in.
fn spoilt(d: &mut Dice, t: &str, with: &[&str]) -> String {
    let i = d.to(t.len() as u64) as usize;
    let c = d.of(with);
    let rest = &t[i + 1..];
    match d.to(3) {
        0 => format!("{}{c}{rest}", &t[..i]),
        1 => format!("{}{rest}", &t[..i]),
        _ => format!("{}{c}{}", &t[..i], &t[i..]),
    }
}

/// The origin takes some texts for moments in UTC that say something else (see `ORIGIN.md`).
fn plain_zone(t: &str) -> bool {
    let t = t.strip_suffix('Z').or(t.strip_suffix("+00:00")).unwrap_or(t);
    !t.get(19..).is_some_and(|x| x.contains(['Z', '+']))
}

fn moments(d: &mut Dice) -> Vec<String> {
    let mut v: Vec<String> = ["", "2018-02-14T00:28:07", "2018-02-14T00:28:07Z", "2018-02-14 00:28:07Z", "2018-02-14 00:28:07", "2018-02-14T00:28:07+00:00", "2018-02-14T00:28:07.133Z", "2018-02-14T00:28:07.133+00:00", "2018-02-14T00:28:07.", "2018-02-14T00:28:07.Z", "2018-02-14T00:28:07.1234567899Z", "2018-02-14t00:28:07Z", "2018-02-14T00:28:07z", "9999-12-31T23:59:59Z", "9999-12-31T23:59:60.999999999Z", "1970-01-01T00:00:00Z", "1969-12-31T23:59:59Z", "0000-01-01T00:00:00Z", "2016-12-31T23:59:60Z", "2016-12-31T23:59:61Z", "2016-12-31T23:60:00Z", "2016-12-31T24:00:00Z", "2015-06-30T23:59:60.5Z"].map(String::from).into();
    for y in [1970, 1999, 2000, 2004, 2100, 9999] {
        for m in 0..=13 {
            for x in [0, 1, 28, 29, 30, 31, 32] {
                v.push(format!("{y}-{m:02}-{x:02}T12:00:00Z"));
            }
        }
    }
    for i in 0..500 {
        let mut t = format!("{}-{:02}-{:02}T{:02}:{:02}:{:02}", 1970 + d.to(8030), 1 + d.to(12), 1 + d.to(31), d.to(24), d.to(60), d.to(61));
        if d.to(2) == 0 {
            t.push('.');
            for _ in 0..=d.to(11) {
                t += &d.to(10).to_string();
            }
        }
        t += d.of(&["Z", "Z", "+00:00", ""]);
        if i % 2 == 1 {
            t = spoilt(d, &t, &["0", "1", "2", "3", "6", "9", "-", ":", ".", "T", "Z", "+", " ", "x"]);
        }
        if plain_zone(&t) {
            v.push(t);
        }
    }
    v
}

const UNITS: [&str; 41] = ["nanos", "nsec", "ns", "usec", "us", "µs", "millis", "msec", "ms", "seconds", "second", "secs", "sec", "s", "minutes", "minute", "min", "mins", "m", "hours", "hour", "hr", "hrs", "h", "days", "day", "d", "weeks", "week", "wk", "wks", "w", "months", "month", "M", "years", "year", "yr", "yrs", "y", "foo"];

fn lengths(d: &mut Dice) -> Vec<String> {
    let mut v: Vec<String> = ["", " ", "0", "00", " 0", "0 ", "0s", "s", "1", "1 ", "1.", "1.s", "1.5", ".5s", "1 2 s", "1. 5 s", "1 .5s", "1.0ns", "0.5us", "0.0005us", "4.2s", "2h 37min", "2h37min", "32ms", "1year 2months 3days 4h 5m 6s 7ms 8us 9ns", "1 hour 12min\t5s", "1.5y", "0.1h", "0.0001h", "1.2.3s", "1s-", "-1s", "1,5s", "1S", "1 Year", "1secondss", "1aseconds", "1seconds seconds", "18446744073709551615s", "18446744073709551616s", "18446744073709551615s 999999999ns", "18446744073709551615s 1s", "584942417355y", "584554049253y", "18446744073709ms", "18446744073710ms", "18446744073709551615ns", "1.0000000000000000000s", "1.00000000000000000000s", "0.9999999999h", "307445734561825860m", "307445734561825861m"].map(String::from).into();
    for u in UNITS {
        v.push(format!("3{u}"));
        v.push(format!("1.5{u}"));
        v.push(format!("2 {u}s"));
    }
    for i in 0..700 {
        let mut t = String::new();
        for _ in 0..=d.to(3) {
            let top = [10, 1000, 1000000, 100000000000000][d.to(4) as usize];
            t += &d.to(top).to_string();
            if d.to(3) == 0 {
                t += &format!(".{}", d.to(10000));
            }
            t += d.of(&["", "", " "]);
            t += d.of(&UNITS[..40]);
            t += d.of(&["", " ", "  "]);
        }
        if i % 4 == 0 && t.is_ascii() {
            t = spoilt(d, &t, &["0", "7", ".", " ", "x", "+", "\t", "s"]);
        }
        v.push(t);
    }
    v
}

fn numbers(d: &mut Dice) -> Vec<String> {
    let mut v = vec![];
    for s in [0, 1, 59, 60, 3599, 3600, 86399, 86400, 951782399, 951782400, 951868800, 2630015, 2630016, 5260032, 31557599, 31557600, 63115200, 4107542399, 4107542400, 253402300799, 253402300800, u64::MAX >> 1, u64::MAX] {
        for n in [0, 1, 999, 1000, 999999, 1000000, 500000000, 999999999] {
            v.push(format!("{s} {n}"));
        }
    }
    for _ in 0..300 {
        let top = [1000000, 253402300800, u64::MAX][d.to(3) as usize];
        let n = [0, d.to(1000) * 1000000, d.to(1000000) * 1000, d.to(1000000000)][d.to(4) as usize];
        v.push(format!("{} {n}", d.to(top)));
    }
    v
}

fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    if let Some(mode) = std::env::args().nth(1) {
        let mut s = String::new();
        std::io::stdin().read_to_string(&mut s).unwrap();
        s.lines().for_each(|l| println!("{}", answer(&mode, l)));
        return;
    }
    let mut d = Dice(2463534242);
    let (t, s, w) = (moments(&mut d), lengths(&mut d), numbers(&mut d));
    for (mode, ls) in [("t", &t), ("l", &t), ("s", &s), ("w", &w)] {
        for part in ls.chunks(20) {
            let (mut a, mut b) = (String::new(), String::new());
            for l in part {
                a += &format!("{l}\n");
                b += &format!("{}\n", answer(mode, l));
            }
            println!("{mode}|{}|{}", escaped(&a), escaped(&b));
        }
    }
}
