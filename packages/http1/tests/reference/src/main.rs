// Reads connections, each up to a byte 30, and writes what the server of hyper hands on of each; with the argument c, responses and what its client hands on.
mod reply;

use bytes::Bytes;
use http_body_util::{BodyExt, Full};
use hyper::{body::Incoming, service::service_fn, Request, Response};
use std::cell::RefCell;
use std::convert::Infallible;
use std::io::{Read, Write};
use std::rc::Rc;
use tokio::io::{AsyncReadExt, AsyncWriteExt};

fn put(out: &mut Vec<u8>, s: &[u8]) {
    for &b in s {
        if b == b'\r' || b == b'\n' || b < 32 {
            out.push(b'^');
            out.push(b + 64);
        } else {
            out.push(b);
        }
    }
}

async fn connection(s: Vec<u8>) -> Vec<u8> {
    let out = Rc::new(RefCell::new(Vec::new()));
    let (mut near, far) = tokio::io::duplex(1 << 20);
    let (o, cut) = (out.clone(), Rc::new(RefCell::new(false)));
    let c = cut.clone();
    let service = service_fn(move |r: Request<Incoming>| {
        let (o, c) = (o.clone(), c.clone());
        async move {
            let (head, body) = r.into_parts();
            match body.collect().await {
                Ok(b) => {
                    let mut o = o.borrow_mut();
                    put(&mut o, head.method.as_str().as_bytes());
                    o.push(b' ');
                    put(&mut o, head.uri.to_string().as_bytes());
                    o.push(b'[');
                    put(&mut o, &b.to_bytes());
                    o.push(b']');
                }
                Err(e) => {
                    *c.borrow_mut() = true;
                    let mut e: &dyn std::error::Error = &e;
                    while let Some(x) = e.source() {
                        e = x;
                    }
                    let part = e.to_string().contains("end of file") || e.to_string().contains("unexpected EOF");
                    o.borrow_mut().push(if part { b'?' } else { b'!' });
                    if std::env::var("WHY").is_ok() {
                        eprintln!("{e}");
                    }
                }
            }
            Ok::<_, Infallible>(Response::new(Full::new(Bytes::from_static(b"ok"))))
        }
    });
    near.write_all(&s).await.unwrap();
    near.shutdown().await.unwrap();
    let io = hyper_util::rt::TokioIo::new(far);
    let server = async {
        let r = hyper::server::conn::http1::Builder::new().half_close(true).serve_connection(io, service).await;
        if let Err(e) = r {
            if !*cut.borrow() {
                out.borrow_mut().push(if e.is_incomplete_message() { b'?' } else { b'!' });
            }
            if std::env::var("WHY").is_ok() {
                eprintln!("{e:?}");
            }
        }
    };
    let mut sink = Vec::new();
    let (_, _) = tokio::join!(server, near.read_to_end(&mut sink));
    let r = out.borrow().clone();
    r
}

fn main() {
    let asker = std::env::args().nth(1).as_deref() == Some("c");
    let mut s = Vec::new();
    std::io::stdin().read_to_end(&mut s).unwrap();
    let rt = tokio::runtime::Builder::new_current_thread().build().unwrap();
    let mut out = Vec::new();
    let mut a = 0;
    for i in 0..s.len() {
        if s[i] == 30 {
            let one = s[a..i].to_vec();
            out.extend(if asker { rt.block_on(reply::reply(one)) } else { rt.block_on(connection(one)) });
            out.push(b'\n');
            a = i + 1;
        }
    }
    std::io::stdout().write_all(&out).unwrap();
}
