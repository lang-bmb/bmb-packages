//! Writes `reference.txt`: a text and what the origin reads in it (each field in brackets, a semicolon
//! after each row), then `>` and what the origin's writer makes of the rows, in gotgan's format
//! `ARGS|STDIN|STDOUT`. The argument is the delimiter.
use csv_core::{ReadRecordResult, ReaderBuilder, WriteResult, WriterBuilder};

type Row = Vec<Vec<u8>>;

fn read(t: &[u8], d: u8) -> Vec<Row> {
    let mut r = ReaderBuilder::new().delimiter(d).build();
    let (mut out, mut ends) = (vec![0; t.len() + 1], vec![0; t.len() + 2]);
    let (mut rows, mut i, mut o, mut e) = (vec![], 0, 0, 0);
    loop {
        let (res, a, b, c) = r.read_record(&t[i..], &mut out[o..], &mut ends[e..]);
        i += a;
        o += b;
        e += c;
        match res {
            ReadRecordResult::InputEmpty => continue,
            ReadRecordResult::Record => {
                let mut from = 0;
                let mut row = vec![];
                for &to in &ends[..e] {
                    row.push(out[from..to].to_vec());
                    from = to;
                }
                rows.push(row);
                o = 0;
                e = 0;
            }
            ReadRecordResult::End => return rows,
            ReadRecordResult::OutputFull | ReadRecordResult::OutputEndsFull => unreachable!(),
        }
    }
}

fn write(rows: &[Row], d: u8) -> Vec<u8> {
    let mut w = WriterBuilder::new().delimiter(d).build();
    let (mut b, mut out) = (vec![0; 4096], vec![]);
    for row in rows {
        for (k, f) in row.iter().enumerate() {
            if k > 0 {
                let (x, n) = w.delimiter(&mut b);
                assert_eq!(x, WriteResult::InputEmpty);
                out.extend(&b[..n]);
            }
            let (x, _, n) = w.field(f, &mut b);
            assert_eq!(x, WriteResult::InputEmpty);
            out.extend(&b[..n]);
        }
        let (x, n) = w.terminator(&mut b);
        assert_eq!(x, WriteResult::InputEmpty);
        out.extend(&b[..n]);
    }
    out
}

fn escaped(t: &[u8]) -> String {
    t.iter()
        .map(|&c| match c {
            b'\\' => "\\\\".to_string(),
            b'\n' => "\\n".to_string(),
            b'|' | 0..=31 | 127.. => format!("\\x{c:02x}"),
            _ => (c as char).to_string(),
        })
        .collect()
}

fn case(t: &[u8], d: u8) {
    let rows = read(t, d);
    let mut out = vec![];
    for row in &rows {
        for f in row {
            out.push(b'[');
            out.extend(f);
            out.push(b']');
        }
        out.push(b';');
    }
    out.push(b'>');
    out.extend(write(&rows, d));
    println!("{}|{}|{}", d as char, escaped(t), escaped(&out));
}

fn main() {
    // The texts of the origin's own tests of its reader (`src/reader.rs`), with the settings it starts from.
    for t in [
        "a",
        "a,b,c",
        "a,b,",
        "a\n",
        "a,b,c\n",
        "a,b,\n",
        "a\r\n",
        "a,b,c\r\n",
        "a,b,\r\n",
        "a\r",
        "a,b,c\r",
        "a,b,\r",
        "a\nb",
        "a,b,c\nx,y,z",
        "a,b,\nx,y,",
        "a\nb\n",
        "a,b,c\nx,y,z\n",
        "a,b,\nx,y,\n",
        "a\r\nb\r\n",
        "a,b,c\r\nx,y,z\r\n",
        "a,b,\r\nx,y,\r\n",
        "a\rb\r",
        "a,b,c\rx,y,z\r",
        "a,b,\rx,y,\r",
        "\n\n\na,b,c\nx,y,z\n\n\n",
        "\r\r\ra,b,c\rx,y,z\r\r\r",
        "\r\n\r\n\r\na,b,c\r\nx,y,z\r\n\r\n\r\n",
        "",
        "\n\n\n\n",
        "\n\na,b\n\n\nx,y\n\n\nm,n\n",
        "\r\n\r\n\r\n\r\n",
        "\r\n\r\na,b\r\n\r\n\r\nx,y\r\n\r\n\r\nm,n\r\n",
        "\r\n\n\r\n\n",
        "\n\r\na,b\r\n\n\r\nx,y\r\n\n\r\nm,n\r\n",
        "\r\r\r\r",
        "\r\ra,b\r\r\rx,y\r\r\rm,n\r",
        "\u{feff}a",
        "a\u{feff}",
        "a,\u{feff}b",
        "\"\"",
        "\"\"\n",
        "\" \"",
        "\" a \"",
        "  \"a\"  ",
        "foo\n1\n",
        "foo\r\n1\r\n",
    ] {
        case(t.as_bytes(), b',');
    }
    // Every text of up to three bytes of those that mean something, and one that does not.
    let few = b"a,\"\n\r";
    let mut all = vec![vec![]];
    for _ in 0..3 {
        all = all.iter().flat_map(|t: &Vec<u8>| few.iter().map(move |&c| [&t[..], &[c]].concat())).collect();
        for t in &all {
            case(t, b',');
        }
    }
    // Longer ones at random, with characters of more than one byte.
    let mut x = 88172645463325252u64;
    let mut next = |n: usize| {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        (x % n as u64) as usize
    };
    let parts = ["a", "b c", ",", ",", ";", ";", "\"", "\"", "\"\"", "\n", "\r\n", "\r", "\t", "\\", "#", "é", "한", "|"];
    for i in 0..400 {
        let t: String = (0..next(30)).map(|_| parts[next(parts.len())]).collect();
        case(t.as_bytes(), b",;,a"[i % 4]);
    }
}
