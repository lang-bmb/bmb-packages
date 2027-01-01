//! Reads lines `echo HEX` as `tests/driver.bmb` does, gives the bytes to a server of the origin
//! that sends back every message (`examples/autobahn-server.rs`), and writes what it sent.
use std::io::{self, BufRead, Cursor, Read, Write};
use tungstenite::protocol::{Role, WebSocket, WebSocketConfig};

struct Pipe {
    from: Cursor<Vec<u8>>,
    to: Vec<u8>,
}
impl Read for Pipe {
    fn read(&mut self, b: &mut [u8]) -> io::Result<usize> {
        match self.from.read(b)? {
            0 => Err(io::ErrorKind::WouldBlock.into()),
            n => Ok(n),
        }
    }
}
impl Write for Pipe {
    fn write(&mut self, b: &[u8]) -> io::Result<usize> {
        self.to.extend_from_slice(b);
        Ok(b.len())
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

fn main() {
    for l in io::stdin().lock().lines() {
        let l = l.unwrap();
        let h = l.split(' ').nth(1).unwrap();
        let x = (0..h.len() / 2).map(|i| u8::from_str_radix(&h[2 * i..2 * i + 2], 16).unwrap()).collect();
        let c = WebSocketConfig::default().max_message_size(Some(1000)).max_frame_size(Some(1000));
        let mut w = WebSocket::from_raw_socket(Pipe { from: Cursor::new(x), to: vec![] }, Role::Server, Some(c));
        let why = loop {
            match w.read() {
                Ok(m) if m.is_text() || m.is_binary() => w.send(m).unwrap(),
                Ok(_) => {}
                Err(tungstenite::Error::Io(_)) => break "",
                Err(tungstenite::Error::ConnectionClosed) => break " end",
                Err(_) => break " wrong",
            }
        };
        let _ = w.flush();
        let o: String = w.get_ref().to.iter().map(|b| format!("{b:02x}")).collect();
        println!("{}{}", if o.is_empty() { "." } else { &o }, why);
    }
}
