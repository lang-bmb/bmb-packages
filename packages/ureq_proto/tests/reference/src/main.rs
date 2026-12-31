// Reads redirects as the driver does and writes the request that ureq-proto sends after each.
use std::io::{Read, Write};
use ureq_proto::client::{Call, RecvBodyResult, RecvResponseResult, RedirectAuthHeaders, SendRequestResult};
use ureq_proto::http::Request;

fn next(s: &[u8]) -> Option<Result<Vec<u8>, &'static str>> {
    let l: Vec<&[u8]> = s.split(|&b| b == b'\n').collect();
    let mut b = Request::builder().method(l[0]).uri(l[1]);
    for f in &l[5..] {
        if let Some(e) = f.iter().position(|&c| c == b'=') {
            b = b.header(&f[..e], &f[e + 1..]);
        }
    }
    let mut out = vec![0; 1 << 16];
    let mut c = Call::new(b.body(()).ok()?).ok()?.proceed();
    c.write(&mut out).ok()?;
    let mut c = match c.proceed().ok()?? {
        SendRequestResult::RecvResponse(c) => c,
        SendRequestResult::SendBody(mut c) => {
            c.write(&[], &mut out).ok()?;
            c.proceed()?
        }
        SendRequestResult::Await100(_) => return None,
    };
    let mut r = b"HTTP/1.1 ".to_vec();
    r.extend_from_slice(l[2]);
    r.extend_from_slice(b" X\r\nLocation: ");
    r.extend_from_slice(l[3]);
    r.extend_from_slice(b"\r\nContent-Length: 0\r\n\r\n");
    c.try_response(&r, true).ok()?;
    let mut c = match c.proceed()? {
        RecvResponseResult::Redirect(c) => c,
        RecvResponseResult::RecvBody(c) => match c.proceed()? {
            RecvBodyResult::Redirect(c) => c,
            _ => return None,
        },
        _ => return None,
    };
    let keep = if l[4].is_empty() { RedirectAuthHeaders::Never } else { RedirectAuthHeaders::SameHost };
    Some(match c.as_new_call(keep) {
        Err(_) => Err("bad"),
        Ok(None) => Err("stop"),
        Ok(Some(c)) => {
            let mut v = c.uri().to_string().into_bytes();
            v.push(b'\n');
            let mut c = c.proceed();
            match c.write(&mut out) {
                Err(_) => Err("unsent"),
                Ok(n) => {
                    v.extend_from_slice(&out[..n]);
                    Ok(v)
                }
            }
        }
    })
}

fn main() {
    let mut s = Vec::new();
    std::io::stdin().read_to_end(&mut s).unwrap();
    let mut out = Vec::new();
    for c in s.split_inclusive(|&b| b == 30) {
        match next(&c[..c.len() - 1]) {
            None => out.extend_from_slice(b"none"),
            Some(Ok(v)) => out.extend_from_slice(&v),
            Some(Err(e)) => out.extend_from_slice(e.as_bytes()),
        }
        out.push(30);
    }
    std::io::stdout().write_all(&out).unwrap();
}
