//! Writes `reference.txt`: bytes and what the origin says of them, in gotgan's format `ARGS|STDIN|STDOUT`.
//! Two answers of the origin are left out, because this package answers otherwise: a reason that is not
//! ASCII (the origin gives none), and a chunk's line without a digit (the origin says 0).
mod texts;
use httparse::{parse_chunk_size, parse_headers, Error, Header, Request, Response, Status, EMPTY_HEADER};

fn span(m: &[u8], t: &[u8]) -> String {
    if t.is_empty() {
        return " -".into();
    }
    let a = t.as_ptr() as usize - m.as_ptr() as usize;
    format!(" {} {}", a, a + t.len())
}

fn ending(m: &[u8], headers: &[Header], end: usize) -> String {
    let mut o = String::new();
    for h in headers {
        o += &span(m, h.name.as_bytes());
        o += &span(m, h.value);
    }
    o + &format!(" {end}")
}

fn fault(e: Error) -> String {
    format!("{e:?}")
}

fn request(m: &[u8]) -> Option<String> {
    let mut h = [EMPTY_HEADER; 8];
    let mut q = Request::new(&mut h);
    Some(match q.parse(m) {
        Err(e) => fault(e),
        Ok(Status::Partial) => "Part".into(),
        Ok(Status::Complete(end)) => {
            let (a, b) = (q.method.unwrap(), q.path.unwrap());
            format!("W{}{} {}", span(m, a.as_bytes()), span(m, b.as_bytes()), q.version.unwrap()) + &ending(m, q.headers, end)
        }
    })
}

fn response(m: &[u8]) -> Option<String> {
    let mut h = [EMPTY_HEADER; 8];
    let mut q = Response::new(&mut h);
    Some(match q.parse(m) {
        Err(e) => fault(e),
        Ok(Status::Partial) => "Part".into(),
        Ok(Status::Complete(end)) => {
            let first = m.iter().skip_while(|c| **c == b'\r' || **c == b'\n').take_while(|c| **c != b'\n');
            if first.clone().any(|c| *c >= 128) {
                return None;
            }
            format!("W {} {}{}", q.version.unwrap(), q.code.unwrap(), span(m, q.reason.unwrap().as_bytes())) + &ending(m, q.headers, end)
        }
    })
}

fn chunk(m: &[u8]) -> Option<String> {
    if !m.is_empty() && !m[0].is_ascii_hexdigit() {
        return None;
    }
    Some(match parse_chunk_size(m) {
        Err(_) => "ChunkSize".into(),
        Ok(Status::Partial) => "Part".into(),
        Ok(Status::Complete((end, size))) => format!("W {size} {end}"),
    })
}

fn headers(m: &[u8]) -> Option<String> {
    let mut h = [EMPTY_HEADER; 8];
    Some(match parse_headers(m, &mut h) {
        Err(e) => fault(e),
        Ok(Status::Partial) => "Part".into(),
        Ok(Status::Complete((end, v))) => "W".to_string() + &ending(m, v, end),
    })
}

/// What stands behind the first line.
fn behind(m: &[u8]) -> &[u8] {
    &m[m.iter().position(|c| *c == b'\n').map_or(0, |i| i + 1)..]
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

fn case(mode: char, m: &[u8]) {
    let said = match mode {
        'q' => request(m),
        'p' => response(m),
        'h' => headers(m),
        _ => chunk(m),
    };
    if let Some(s) = said {
        println!("{mode}|{}|{s}", escaped(m));
    }
}

struct Dice(u64);
impl Dice {
    fn to(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % n as u64) as usize
    }
}

fn main() {
    for m in texts::HEADS {
        case('q', m);
        case('p', m);
        case('h', behind(m));
    }
    for m in texts::CHUNKS {
        case('c', m);
    }
    let whole: [(char, &[u8]); 4] = [
        ('q', b"\r\n\nGET /a?b HTTP/1.0\nA: b c \r\nd:\t\r\n\r\nxy"),
        ('p', b"\nHTTP/1.1 204 No Content\r\nA:b\nc: \t d\t\n\nxy"),
        ('h', b"A: b c \r\nd:\t\r\nEf:g\n\r\nxy"),
        ('c', b"1aF \t;x=y\r\nxy"),
    ];
    // Cut short after every byte, and with every byte replaced by each of some others.
    let others = [0, 9, 10, 13, 32, 34, 47, 48, 58, 59, 65, 71, 127, 128, 255];
    for (mode, m) in whole {
        for n in 0..=m.len() {
            case(mode, &m[..n]);
        }
        for i in 0..m.len() {
            for c in others {
                let mut t = m.to_vec();
                t[i] = c;
                case(mode, &t);
            }
        }
    }
    for n in 7..=9 {
        let mut t = b"GET / HTTP/1.1\r\n".to_vec();
        for _ in 0..n {
            t.extend(b"a: b\r\n");
        }
        case('q', &t);
        t.extend(b"\r\n");
        case('q', &t);
    }
    // One to three changes at random places of the origin's texts.
    let mut dice = Dice(93);
    let pieces: [&[u8]; 12] = [b"\r", b"\n", b"\r\n", b" ", b":", b"\0", b"\x7f", b"\xc3\xa9", b"\xff", b"a", b"9", b"\r\n\r\n"];
    for k in 0..800 {
        let mut t = texts::HEADS[dice.to(texts::HEADS.len())].to_vec();
        for _ in 0..1 + dice.to(3) {
            let i = dice.to(t.len() + 1);
            let j = (i + dice.to(3)).min(t.len());
            let p = pieces[dice.to(pieces.len())];
            t.splice(i..j, p.iter().copied());
        }
        case(if k % 2 == 0 { 'q' } else { 'p' }, &t);
        if k % 4 == 0 {
            case('h', behind(&t));
        }
    }
}
