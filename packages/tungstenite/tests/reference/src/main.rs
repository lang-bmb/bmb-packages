//! Answers the lines that `tests/driver.bmb` reads, with the origin crate
//! `tungstenite` 0.30.0. With the argument `words` a refusal is the origin's
//! error in full.
//!
//!     cargo run --release --manifest-path tests/reference/Cargo.toml < lines

use std::io::{BufRead, Cursor, Read, Write};
use tungstenite::error::{Error, ProtocolError};
use tungstenite::handshake::client::ClientHandshake;
use tungstenite::handshake::derive_accept_key;
use tungstenite::handshake::machine::TryParse;
use tungstenite::handshake::server::{create_response, Request};
use tungstenite::protocol::frame::coding::OpCode;
use tungstenite::protocol::frame::{Frame, FrameHeader};
use tungstenite::protocol::{Role, WebSocket, WebSocketConfig};
use tungstenite::Message;

/// A connection that gives the bytes that came and takes what is sent.
struct Line(Cursor<Vec<u8>>);

impl Read for Line {
    fn read(&mut self, b: &mut [u8]) -> std::io::Result<usize> {
        self.0.read(b)
    }
}

impl Write for Line {
    fn write(&mut self, b: &[u8]) -> std::io::Result<usize> {
        Ok(b.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

fn bytes(s: &str) -> Vec<u8> {
    (0..s.len() / 2).map(|i| u8::from_str_radix(&s[2 * i..2 * i + 2], 16).unwrap()).collect()
}

fn hex(b: &[u8]) -> String {
    if b.is_empty() {
        return ".".into();
    }
    b.iter().map(|x| format!("{x:02x}")).collect()
}

fn no(e: impl std::fmt::Debug) -> String {
    if std::env::args().nth(1).is_some() {
        format!("no {e:?}")
    } else {
        "no".into()
    }
}

fn hear(server: bool, most: usize, x: Vec<u8>) -> String {
    let role = if server { Role::Server } else { Role::Client };
    let c = WebSocketConfig::default().max_message_size(Some(most)).max_frame_size(Some(most));
    let mut w = WebSocket::from_raw_socket(Line(Cursor::new(x)), role, Some(c));
    let mut out = String::new();
    loop {
        match w.read() {
            Ok(Message::Text(t)) => out += &format!("text {} ", hex(t.as_bytes())),
            Ok(Message::Binary(b)) => out += &format!("binary {} ", hex(&b)),
            Ok(Message::Ping(b)) => out += &format!("ping {} ", hex(&b)),
            Ok(Message::Pong(b)) => out += &format!("pong {} ", hex(&b)),
            Ok(Message::Close(None)) => return out + "close",
            Ok(Message::Close(Some(f))) => {
                return out + &format!("close {} {}", u16::from(f.code), hex(f.reason.as_bytes()))
            }
            Ok(Message::Frame(_)) => unreachable!(),
            Err(Error::Protocol(ProtocolError::ResetWithoutClosingHandshake)) => return out + "more",
            Err(e) => return out + &no(e),
        }
    }
}

fn write(last: bool, kind: u8, key: &str, body: Vec<u8>) -> String {
    let mask = (key != "-").then(|| bytes(key).try_into().unwrap());
    let h = FrameHeader { is_final: last, opcode: OpCode::from(kind), mask, ..FrameHeader::default() };
    let mut v = Vec::new();
    Frame::from_payload(h, body.into()).format(&mut v).unwrap();
    hex(&v)
}

fn ask(x: &[u8]) -> String {
    match Request::try_parse(x) {
        Ok(None) => "part".into(),
        Ok(Some((_, r))) => match create_response(&r) {
            Ok(a) => a.headers()["sec-websocket-accept"].to_str().unwrap().into(),
            Err(e) => no(e),
        },
        Err(e) => no(e),
    }
}

/// The key of the request is fixed, so the key of its answer is as well.
fn agree(x: Vec<u8>) -> String {
    let r = tungstenite::http::Request::builder()
        .uri("ws://a/")
        .header("Host", "a")
        .header("Connection", "Upgrade")
        .header("Upgrade", "websocket")
        .header("Sec-WebSocket-Version", "13")
        .header("Sec-WebSocket-Key", "dGhlIHNhbXBsZSBub25jZQ==")
        .body(())
        .unwrap();
    match ClientHandshake::start(Line(Cursor::new(x)), r, None).unwrap().handshake() {
        Ok(_) => "ok".into(),
        Err(e) => no(e.to_string()),
    }
}

fn main() {
    let mut out = std::io::BufWriter::new(std::io::stdout());
    for l in std::io::stdin().lock().lines() {
        let l = l.unwrap();
        let f: Vec<&str> = l.split(' ').collect();
        let a = match f[0] {
            "hear" => hear(f[1] == "s", f[2].parse().unwrap(), bytes(f[3])),
            "write" => write(f[1] == "1", f[2].parse().unwrap(), f[3], bytes(f[4])),
            "sign" => derive_accept_key(&bytes(f[1])),
            "ask" => ask(&bytes(f[1])),
            _ => agree(bytes(f[2])),
        };
        writeln!(out, "{a}").unwrap();
    }
}
