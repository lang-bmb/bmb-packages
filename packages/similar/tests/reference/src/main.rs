//! Writes `reference.txt`: two texts and what the origin says of them, in gotgan's format
//! `ARGS|STDIN|STDOUT`. With `steps` as the argument, the steps `myers::diff` gives for the bytes;
//! with a number, the unified form of the lines with that many equal lines around a change, from the
//! origin's `Replace`, `group_diff_ops` and `UnifiedHunkHeader`. The origin's `TextDiff` also moves
//! the steps about (`Compact`), which the package leaves out, so it is not used here.
use similar::algorithms::{myers, Capture, Replace};
use similar::udiff::UnifiedHunkHeader;
use similar::{group_diff_ops, DiffOp, DiffableStr};
use std::fmt::Write;

fn escaped(s: &str) -> String {
    let mut t = String::new();
    for c in s.chars() {
        match c {
            '\\' => t.push_str("\\\\"),
            '\n' => t.push_str("\\n"),
            '|' => t.push_str("\\x7c"),
            c if (c as u32) < 32 => write!(t, "\\x{:02x}", c as u32).unwrap(),
            c => t.push(c),
        }
    }
    t
}

fn steps(a: &str, b: &str) {
    let mut d = Capture::new();
    myers::diff(&mut d, a.as_bytes(), 0..a.len(), b.as_bytes(), 0..b.len()).unwrap();
    let mut t = String::new();
    for o in d.into_ops() {
        let (c, i, j, n) = match o {
            DiffOp::Equal { old_index, new_index, len } => ('=', old_index, new_index, len),
            DiffOp::Delete { old_index, old_len, new_index } => ('-', old_index, new_index, old_len),
            DiffOp::Insert { old_index, new_index, new_len } => ('+', old_index, new_index, new_len),
            DiffOp::Replace { .. } => unreachable!(),
        };
        writeln!(t, "{c}{i},{j},{n}").unwrap();
    }
    println!("steps|{}\\x00{}|{}", escaped(a), escaped(b), escaped(&t));
}

fn unified(a: &str, b: &str, radius: usize) {
    let (x, y) = (a.tokenize_lines(), b.tokenize_lines());
    let mut d = Replace::new(Capture::new());
    myers::diff(&mut d, &x[..], 0..x.len(), &y[..], 0..y.len()).unwrap();
    let mut t = String::new();
    for g in group_diff_ops(d.into_inner().into_ops(), radius) {
        writeln!(t, "{}", UnifiedHunkHeader::new(&g)).unwrap();
        for o in g {
            let equal = matches!(o, DiffOp::Equal { .. });
            let left = x[o.old_range()].iter().map(|l| (if equal { ' ' } else { '-' }, l));
            let right = y[o.new_range()].iter().filter(|_| !equal).map(|l| ('+', l));
            for (c, l) in left.chain(right) {
                write!(t, "{c}{l}").unwrap();
                if !l.ends_with(['\r', '\n']) {
                    writeln!(t, "\n\\ No newline at end of file").unwrap();
                }
            }
        }
    }
    println!("{radius}|{}\\x00{}|{}", escaped(a), escaped(b), escaped(&t));
}

fn main() {
    // The texts of the origin's own tests (`src/udiff.rs`).
    let long = "a\nb\nc\nd\ne\nf\ng\nh\ni\nj\nk\nl\nm\nn\no\np\nq\nr\ns\nt\nu\nv\nw\nx\ny\nz\nA\nB\nC\nD\nE\nF\nG\nH\nI\nJ\nK\nL\nM\nN\nO\nP\nQ\nR\nS\nT\nU\nV\nW\nX\nY\nZ";
    let changed = "a\nb\nc\nd\ne\nf\ng\nh\ni\nj\nk\nl\nm\nn\no\np\nq\nr\nS\nt\nu\nv\nw\nx\ny\nz\nA\nB\nC\nD\nE\nF\nG\nH\nI\nJ\nK\nL\nM\nN\no\nP\nQ\nR\nS\nT\nU\nV\nW\nX\nY\nZ";
    for (a, b) in [(long, changed), ("abc", "abc"), ("a\n", "b"), ("", ""), ("", "a\n"), ("a\n", "")] {
        steps(a, b);
        for radius in [0, 3] {
            unified(a, b, radius);
        }
    }
    // The example of Myers' paper.
    steps("ABCABBA", "CBABAC");
    let mut x = 88172645463325252u64;
    let mut next = |n: usize| {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        (x % n as u64) as usize
    };
    // Bytes made at random over few letters; every other second text is the first with a few places
    // changed.
    for i in 0..300 {
        let few = [2, 3, 5, 20][i % 4];
        let n = next(30);
        let a: String = (0..n).map(|_| (b'a' + next(few) as u8) as char).collect();
        let b: String = if i % 8 < 4 {
            let n = next(30);
            (0..n).map(|_| (b'a' + next(few) as u8) as char).collect()
        } else {
            a.chars().filter_map(|c| match next(6) {
                0 => None,
                1 => Some((b'a' + next(few) as u8) as char),
                _ => Some(c),
            }).collect()
        };
        steps(&a, &b);
    }
    // Lines made at random, with every ending the origin knows, and none at the end.
    let words = ["a", "b", "c", "", "x y", "é한", "d", "e"];
    for i in 0..300 {
        let few = [2, 4, 8][i % 3];
        let mut line = |few: usize| format!("{}{}", words[next(few)], if i % 4 > 0 { "\n" } else { ["\n", "\r\n", "\r"][next(3)] });
        let a: Vec<String> = (0..(i * 7) % 31).map(|_| line(few)).collect();
        let mut b: Vec<String> = if i % 5 == 0 { (0..(i * 11) % 23).map(|_| line(few)).collect() } else { a.clone() };
        for k in 0..i % 4 {
            b.insert((i * 13 + k * 5) % (b.len() + 1), line(8));
            if b.len() > 2 {
                b.remove((i * 17 + k * 3) % b.len());
            }
        }
        let (mut a, b) = (a.concat(), b.concat());
        if i % 6 == 0 {
            a.pop();
        }
        unified(&a, &b, [3, 1, 0, 2, 100][i % 5]);
    }
}
