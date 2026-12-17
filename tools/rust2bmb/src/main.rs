//! `rust2bmb [-o DIR] FILE.rs[=UNIT]..`: converts each file into a BMB unit
//! (named UNIT, or after the file). The units go to DIR/UNIT.bmb, or one
//! after another to standard output. Standard error gets one report line per
//! construct that was not rewritten (`file:line:col: kind: reason`) and, per
//! file, a summary with the counts. With `--checkable` the units hold only
//! what carries no report, with the effects the bodies settle written.
//!
//! `rust2bmb --extract [--cases] FILE.rs..`: the public functions and the
//! tests of the files as JSON, or the skeleton of a case file.

use std::process::ExitCode;

const USAGE: &str = "usage: rust2bmb [--checkable] [-o DIR] FILE.rs[=UNIT]..\n       rust2bmb --extract [--cases] FILE.rs..";

fn main() -> ExitCode {
    if std::env::args().nth(1).as_deref() == Some("--extract") {
        return extract(std::env::args().skip(2).collect());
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
                    let stem = std::path::Path::new(&a)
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
    let mut sources = Vec::new();
    for path in &paths {
        match std::fs::read_to_string(path) {
            Ok(s) => sources.push(s),
            Err(e) => {
                eprintln!("rust2bmb: {path}: {e}");
                return ExitCode::from(2);
            }
        }
    }
    let pairs: Vec<(&str, &str)> = paths
        .iter()
        .zip(&sources)
        .map(|(p, s)| (p.as_str(), s.as_str()))
        .collect();
    let found = match rust2bmb::extract::extract(&pairs) {
        Ok(f) => f,
        Err((k, e)) => {
            let s = e.span().start();
            eprintln!("{}:{}:{}: parse error: {e}", paths[k], s.line, s.column + 1);
            return ExitCode::from(1);
        }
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
