//! `rust2bmb [-o DIR] FILE.rs[=UNIT]..`: converts each file into a BMB unit
//! (named UNIT, or after the file). The units go to DIR/UNIT.bmb, or one
//! after another to standard output. Standard error gets one report line per
//! construct that was not rewritten (`file:line:col: kind: reason`) and, per
//! file, a summary with the counts. With `--checkable` the units hold only
//! what carries no report, with the effects the bodies settle written.
//!
//! `rust2bmb --extract [--cases] FILE.rs..`: the public functions and the
//! tests of the files as JSON, or the skeleton of a case file.
//!
//! `rust2bmb --reference DIR CRATE=VERSION UNIT FILE.rs..`: the program that
//! asks the origin and the driver that asks the port, written from the
//! signatures into the package at DIR.

use std::process::ExitCode;

const USAGE: &str = "usage: rust2bmb [--checkable] [-o DIR] FILE.rs[=UNIT]..\n       rust2bmb --extract [--cases] FILE.rs..\n       rust2bmb --reference DIR CRATE=VERSION UNIT FILE.rs..\n       rust2bmb --tables [-o DIR] FILE.rs [TABLE | UNIT=TABLE[+TABLE..][:DEFAULT]..]";

fn main() -> ExitCode {
    if std::env::args().nth(1).as_deref() == Some("--extract") {
        return extract(std::env::args().skip(2).collect());
    }
    if std::env::args().nth(1).as_deref() == Some("--reference") {
        return reference(std::env::args().skip(2).collect());
    }
    if std::env::args().nth(1).as_deref() == Some("--tables") {
        return match tables(std::env::args().skip(2).collect()) {
            Ok(()) => ExitCode::SUCCESS,
            Err(e) => {
                eprintln!("rust2bmb: {e}");
                ExitCode::from(2)
            }
        };
    }
    let mut args = std::env::args().skip(1);
    let mut out_dir: Option<String> = None;
    let mut options = rust2bmb::Options::default();
    let mut inputs: Vec<(String, String)> = Vec::new();
    while let Some(a) = args.next() {
        if a == "-o" {
            out_dir = args.next();
        } else if a == "--checkable" {
            options.checkable = true;
        } else if a.starts_with('-') {
            eprintln!("{USAGE}");
            return ExitCode::from(2);
        } else {
            let (path, unit) = match a.split_once('=') {
                Some((p, u)) => (p.to_string(), u.to_string()),
                None => {
                    // `a/mod.rs` is the module `a`.
                    let path = std::path::Path::new(&a);
                    let named = match path.parent() {
                        Some(dir) if path.ends_with("mod.rs") => dir,
                        _ => path,
                    };
                    let stem = named
                        .file_stem()
                        .map(|s| s.to_string_lossy().into_owned())
                        .unwrap_or_default();
                    (a.clone(), stem)
                }
            };
            // The crate's root file: `use crate::Name;` names its unit.
            let name = std::path::Path::new(&path)
                .file_name()
                .map(|s| s.to_string_lossy().into_owned());
            if matches!(name.as_deref(), Some("lib.rs" | "main.rs")) {
                options.root = Some(unit.clone());
            }
            inputs.push((path, unit));
        }
    }
    if inputs.is_empty() {
        eprintln!("{USAGE}");
        return ExitCode::from(2);
    }
    let mut sources = Vec::new();
    for (path, _) in &inputs {
        match std::fs::read_to_string(path) {
            Ok(s) => sources.push(s),
            Err(e) => {
                eprintln!("rust2bmb: {path}: {e}");
                return ExitCode::from(2);
            }
        }
    }
    let pairs: Vec<(&str, &str)> = sources
        .iter()
        .zip(&inputs)
        .map(|(s, (_, u))| (s.as_str(), u.as_str()))
        .collect();
    let outputs = match rust2bmb::convert_all_with(&pairs, &options) {
        Ok(o) => o,
        Err((k, e)) => {
            let s = e.span().start();
            eprintln!(
                "{}:{}:{}: parse error: {e}",
                inputs[k].0,
                s.line,
                s.column + 1
            );
            return ExitCode::from(1);
        }
    };
    for (((path, unit), src), result) in inputs.iter().zip(&sources).zip(&outputs) {
        match &out_dir {
            Some(dir) => {
                let file = std::path::Path::new(dir).join(format!("{unit}.bmb"));
                if let Err(e) = std::fs::write(&file, &result.text) {
                    eprintln!("rust2bmb: {}: {e}", file.display());
                    return ExitCode::from(2);
                }
            }
            None => print!("{}", result.text),
        }
        for f in &result.findings {
            eprintln!("{path}:{}:{}: {}: {}", f.line, f.column, f.kind, f.reason);
        }
        eprintln!(
            "summary {path}: {} code lines, {} items: {} written ({} with no report), {} dropped; {} reports, {} rewrites",
            rust2bmb::code_lines(src),
            result.items,
            result.items_emitted,
            result.items_clean,
            result.items - result.items_emitted,
            result.findings.len(),
            result.rewrites.values().sum::<usize>()
        );
        if options.checkable {
            eprintln!(
                "checkable {path}: {} items and functions left out",
                result.left_out
            );
        }
        for (k, n) in result.kinds() {
            eprintln!("report {path}: {n} {k}");
        }
        for (k, n) in &result.rewrites {
            eprintln!("rewrite {path}: {n} {k}");
        }
    }
    if options.checkable {
        eprintln!(
            "checkable: effects written for {} functions",
            outputs.iter().map(|o| o.effects_written).sum::<usize>()
        );
    }
    ExitCode::SUCCESS
}

/// `rust2bmb --extract [--cases] FILE.rs..`: the public functions and the
/// tests of the files, as JSON on standard output (with `--cases`, the
/// skeleton of a case file instead). Standard error gets the counts.
fn extract(args: Vec<String>) -> ExitCode {
    let cases = args.iter().any(|a| a == "--cases");
    let paths: Vec<&String> = args.iter().filter(|a| *a != "--cases").collect();
    if paths.is_empty() || paths.iter().any(|p| p.starts_with('-')) {
        eprintln!("{USAGE}");
        return ExitCode::from(2);
    }
    let found = match read(&paths) {
        Ok(f) => f,
        Err(code) => return code,
    };
    if cases {
        print!("{}", found.cases_skeleton());
    } else {
        print!("{}", found.json());
    }
    let assertions: usize = found.tests.iter().map(|t| t.assertions.len()).sum();
    let literals: usize = found
        .tests
        .iter()
        .flat_map(|t| &t.assertions)
        .map(|a| a.literals.len())
        .sum();
    eprintln!(
        "extract: {} public functions, {} tests, {} assertions, {} string literals in them",
        found.functions.len(),
        found.tests.len(),
        assertions,
        literals
    );
    ExitCode::SUCCESS
}

/// Reads the files and lists their public functions and tests.
fn read(paths: &[&String]) -> Result<rust2bmb::extract::Extract, ExitCode> {
    let mut sources = Vec::new();
    for path in paths {
        match std::fs::read_to_string(path) {
            Ok(s) => sources.push(s),
            Err(e) => {
                eprintln!("rust2bmb: {path}: {e}");
                return Err(ExitCode::from(2));
            }
        }
    }
    let pairs: Vec<(&str, &str)> = paths
        .iter()
        .zip(&sources)
        .map(|(p, s)| (p.as_str(), s.as_str()))
        .collect();
    match rust2bmb::extract::extract(&pairs) {
        Ok(f) => Ok(f),
        Err((k, e)) => {
            let s = e.span().start();
            eprintln!("{}:{}:{}: parse error: {e}", paths[k], s.line, s.column + 1);
            Err(ExitCode::from(1))
        }
    }
}

/// `rust2bmb --tables [-o DIR] FILE.rs ..`. Without a table it lists them; a
/// name gives the rows as JSON, `UNIT=TABLE[:DEFAULT]` a unit of BMB (`UNIT=A+B` for sets).
fn tables(mut args: Vec<String>) -> Result<(), String> {
    let mut dir = None;
    if args.first().is_some_and(|a| a == "-o") && args.len() > 1 {
        dir = Some(args.remove(1));
        args.remove(0);
    }
    let path = args.first().ok_or(USAGE)?;
    let src = std::fs::read_to_string(path).map_err(|e| format!("{path}: {e}"))?;
    let found = rust2bmb::tables::read(&src).map_err(|e| format!("{path}: {e}"))?;
    for l in &found.left {
        eprintln!("not read: {l}");
    }
    if args.len() == 1 {
        for t in &found.tables {
            println!("{path}:{}: {}: {}", t.line, t.name, t.shape());
        }
    }
    for a in &args[1..] {
        let Some((unit, table)) = a.split_once('=') else {
            println!("{}", found.find(a)?.json());
            continue;
        };
        let (table, default) = match table.rsplit_once(':') {
            Some((t, d)) if !t.ends_with(':') => (t, Some(d)),
            _ => (table, None),
        };
        let text = if table.contains('+') {
            found.unit(&found.union(table)?, unit, default)?
        } else {
            found.unit(found.find(table)?, unit, default)?
        };
        match &dir {
            Some(d) => std::fs::write(format!("{d}/{unit}.bmb"), text)
                .map_err(|e| format!("{d}/{unit}.bmb: {e}"))?,
            None => print!("{text}"),
        }
    }
    Ok(())
}

/// `rust2bmb --reference DIR CRATE=VERSION UNIT FILE.rs..`. A file that is
/// there already is kept: after the first time both programs are edited.
fn reference(args: Vec<String>) -> ExitCode {
    let paths: Vec<&String> = args.iter().skip(3).collect();
    let krate = args.get(1).and_then(|c| c.split_once('='));
    let (Some((name, version)), false) = (krate, paths.is_empty()) else {
        eprintln!("{USAGE}");
        return ExitCode::from(2);
    };
    let found = match read(&paths) {
        Ok(f) => f,
        Err(code) => return code,
    };
    let sources: Vec<(&str, String)> = paths
        .iter()
        .filter_map(|p| Some((p.as_str(), std::fs::read_to_string(p).ok()?)))
        .collect();
    let texts: Vec<(&str, &str)> = sources.iter().map(|(p, s)| (*p, s.as_str())).collect();
    // The port, when it is there already.
    let port =
        std::fs::read_to_string(format!("{}/src/{}.bmb", args[0], args[2])).unwrap_or_default();
    let r = rust2bmb::reference::reference(&found, &texts, name, version, &args[2], &port);
    let dir = std::path::Path::new(&args[0]).join("tests");
    for (file, text) in [
        ("reference/Cargo.toml", &r.cargo_toml),
        ("reference/src/main.rs", &r.main_rs),
        ("reference/functions.json", &r.functions_json),
        ("driver.bmb", &r.driver_bmb),
    ] {
        let file = dir.join(file);
        if file.exists() {
            eprintln!("reference: {} is there already and is kept", file.display());
            continue;
        }
        let made = std::fs::create_dir_all(file.parent().unwrap_or(&dir));
        if let Err(e) = made.and_then(|()| std::fs::write(&file, text)) {
            eprintln!("rust2bmb: {}: {e}", file.display());
            return ExitCode::from(2);
        }
    }
    for l in &r.left {
        eprintln!("by hand: {l}");
    }
    eprintln!(
        "reference: {} functions served, {} left to be written by hand",
        r.served,
        r.left.len()
    );
    ExitCode::SUCCESS
}
