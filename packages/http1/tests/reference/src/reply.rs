// What the client of hyper hands on of a response, which stands behind a letter for the method of the request.
use bytes::Bytes;
use http_body_util::{BodyExt, Empty};
use crate::put;
use hyper::Request;
use tokio::io::{AsyncReadExt, AsyncWriteExt};

fn part(e: &hyper::Error) -> bool {
    let mut e: &dyn std::error::Error = e;
    let mut all = e.to_string();
    while let Some(x) = e.source() {
        e = x;
        all += &e.to_string();
    }
    if std::env::var("WHY").is_ok() {
        eprintln!("{all}");
    }
    all.contains("end of file") || all.contains("unexpected EOF") || all.contains("before message completed")
}

pub async fn reply(s: Vec<u8>) -> Vec<u8> {
    let mut out = Vec::new();
    if s.is_empty() {
        return out;
    }
    let (mut near, far) = tokio::io::duplex(1 << 20);
    let (mut send, conn) = hyper::client::conn::http1::handshake(hyper_util::rt::TokioIo::new(far)).await.unwrap();
    let conn = tokio::spawn(async move { let _ = conn.with_upgrades().await; });
    let (m, u) = match s[0] { b'C' => ("CONNECT", "a:80"), b'H' => ("HEAD", "/"), _ => ("GET", "/") };
    let ask = tokio::spawn(send.send_request(Request::builder().method(m).uri(u).header("host", "a").body(Empty::<Bytes>::new()).unwrap()));
    let mut seen = Vec::new();
    let mut b = [0u8; 512];
    while !seen.ends_with(b"\r\n\r\n") {
        let n = near.read(&mut b).await.unwrap();
        seen.extend_from_slice(&b[..n]);
    }
    near.write_all(&s[1..]).await.unwrap();
    near.shutdown().await.unwrap();
    match ask.await.unwrap() {
        Err(e) => out.push(if part(&e) { b'?' } else { b'!' }),
        Ok(r) => {
            let code = r.status().as_u16();
            if code == 101 || s[0] == b'C' && (200..300).contains(&code) {
                out.push(b'~');
            } else {
                match r.into_body().collect().await {
                    Ok(b) => {
                        out.extend(format!("{code}[").bytes());
                        put(&mut out, &b.to_bytes());
                        out.push(b']');
                    }
                    Err(e) => out.push(if part(&e) { b'?' } else { b'!' }),
                }
            }
        }
    }
    conn.abort();
    out
}
