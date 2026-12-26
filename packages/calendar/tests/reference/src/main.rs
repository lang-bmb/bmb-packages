//! Computes `../reference.txt` with the origin crate (`time` 0.3.55):
//!
//!     cargo run --release > ../reference.txt
//!
//! Each case names an operation of `../driver.bmb` whose result is one number
//! for many results of the package: every date of the range (`days`), dates
//! and errors for every small input (`inputs`), and pseudo-random dates moved
//! (`moves`). The functions here follow the driver's, call by call.

use time::error::ComponentRange;
use time::util::{days_in_month, days_in_year, is_leap_year, weeks_in_year};
use time::{Date, Month, SignedDuration, Weekday};

const START: u64 = 14695981039346656037;

fn mix(h: u64, v: i64) -> u64 {
    (h ^ (v + 4_000_000_000) as u64).wrapping_mul(1099511628211)
}

fn mix_date(h: u64, d: Date) -> u64 {
    mix(mix(h, d.year() as i64), d.ordinal() as i64)
}

fn mix_option(h: u64, d: Option<Date>) -> u64 {
    d.map_or(mix(h, -1), |d| mix_date(h, d))
}

fn mix_result(h: u64, d: Result<Date, ComponentRange>) -> u64 {
    match d {
        Ok(d) => mix_date(h, d),
        Err(e) => {
            let k = mix(h, if e.is_conditional() { -3 } else { -2 });
            e.name().bytes().fold(k, |k, b| mix(k, b as i64))
        }
    }
}

fn month(n: u8) -> Month {
    Month::try_from(n).unwrap()
}

fn weekday(n: u8) -> Weekday {
    Weekday::Monday.nth_next(n)
}

fn days(from: i32, to: i32) -> u64 {
    let mut h = START;
    let first = |y| Date::from_ordinal_date(y, 1).unwrap().to_julian_day();
    for n in first(from)..first(to) + days_in_year(to) as i32 {
        h = mix(h, n as i64);
        let d = Date::from_julian_day(n).unwrap();
        h = mix_date(h, d);
        h = mix(h, d.to_julian_day() as i64);
        let (y, m, dd) = d.to_calendar_date();
        h = mix(mix(h, m as i64), dd as i64);
        h = mix(mix(h, d.month() as i64), d.day() as i64);
        let (wy, w, wd) = d.to_iso_week_date();
        h = mix(mix(mix(h, wy as i64), w as i64), wd.number_from_monday() as i64);
        h = mix(mix(mix(h, d.iso_week() as i64), d.sunday_based_week() as i64), d.monday_based_week() as i64);
        h = mix(h, d.weekday().number_from_monday() as i64);
        h = mix_option(mix_option(h, d.next_day()), d.previous_day());
        h = mix_result(h, Date::from_calendar_date(y, m, dd));
        h = mix_result(h, Date::from_iso_week_date(wy, w, wd));
    }
    h
}

fn inputs(from: i32, to: i32) -> u64 {
    let mut h = START;
    for y in from - 1..to + 2 {
        h = mix(h, is_leap_year(y) as i64);
        h = mix(mix(h, days_in_year(y) as i64), weeks_in_year(y) as i64);
        for m in 1..13 {
            h = mix(h, days_in_month(month(m), y) as i64);
            for d in 0..34 {
                h = mix_result(h, Date::from_calendar_date(y, month(m), d));
            }
        }
        for o in 0..369 {
            h = mix_result(h, Date::from_ordinal_date(y, o));
        }
        for w in 0..56 {
            for k in 0..7 {
                h = mix_result(h, Date::from_iso_week_date(y, w, weekday(k)));
            }
        }
    }
    h
}

fn step(x: u64) -> u64 {
    x.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407)
}

/// The origin's occurrence methods panic where the port gives `None`; its
/// `Option` versions are private. This asks the date's distance to the end of
/// the range first.
fn occurrence(d: Date, w: Weekday, n: u8, next: bool) -> Option<Date> {
    let wd = |w: Weekday| w.number_days_from_monday() as i32;
    let one = if next { wd(w) - wd(d.weekday()) } else { wd(d.weekday()) - wd(w) };
    let far = (one + 6).rem_euclid(7) + 1 + 7 * (n as i32 - 1);
    let day = d.to_julian_day();
    if next {
        (day + far <= Date::MAX.to_julian_day()).then(|| d.nth_next_occurrence(w, n))
    } else {
        (day - far >= Date::MIN.to_julian_day()).then(|| d.nth_prev_occurrence(w, n))
    }
}

fn moves(seed: u64, n: u64) -> u64 {
    let (mut h, mut x) = (START, seed);
    for _ in 0..n {
        x = step(x);
        let d = Date::from_julian_day(((x >> 33) % 7304484) as i32 - 1930999).unwrap();
        h = mix_date(h, d);
        x = step(x);
        let wide = SignedDuration::days(((x >> 33) % 16000001) as i64 - 8000000);
        h = mix_option(mix_option(h, d.checked_add(wide)), d.checked_sub(wide));
        h = mix_date(mix_date(h, d.saturating_add(wide)), d.saturating_sub(wide));
        x = step(x);
        let near = SignedDuration::days(((x >> 33) % 801) as i64 - 400);
        h = mix_option(mix_option(h, d.checked_add(near)), d.checked_sub(near));
        x = step(x);
        let w = weekday(((x >> 33) % 7) as u8);
        let k = ((x >> 40) % 255) as u8 + 1;
        h = mix_option(mix_option(h, occurrence(d, w, 1, true)), occurrence(d, w, 1, false));
        h = mix_option(mix_option(h, occurrence(d, w, k, true)), occurrence(d, w, k, false));
        x = step(x);
        h = mix_result(h, d.replace_year(((x >> 33) % 20005) as i32 - 10002));
        h = mix_result(h, d.replace_month(month(((x >> 40) % 12) as u8 + 1)));
        h = mix_result(h, d.replace_day(((x >> 45) % 34) as u8));
        h = mix_result(h, d.replace_ordinal(((x >> 36) % 369) as u16));
    }
    h
}

fn main() {
    println!("# Generated by tests/reference (time 0.3.55). Same format as cases.txt.");
    println!("# days A B: one number for every date of the years A to B and all that is read off it.");
    let centuries = || (-100..100).map(|c| (c * 100, c * 100 + 99)).map(|(a, b)| (a.max(-9999), b));
    for (a, b) in centuries() {
        println!("days {a} {b}||{}", days(a, b));
    }
    println!("# inputs A B: one number for every small input, right or wrong, with the years A-1 to B+1.");
    for (a, b) in centuries() {
        println!("inputs {a} {b}||{}", inputs(a, b));
    }
    println!("# moves SEED N: one number for N pseudo-random dates, each moved and changed.");
    for seed in 1..=40 {
        println!("moves {seed} 50000||{}", moves(seed, 50000));
    }
}
