//! Encrypted connections: one request, one answer, then they are closed.
use crate::Inner;
use crate::http::{Head, bad};
use rustls::pki_types::ServerName;
use rustls::{ClientConnection, ServerConnection, StreamOwned};
use std::io::{self, BufReader, Read, Write};
use std::net::{IpAddr, TcpStream};
use std::time::Duration;

pub type Server = BufReader<StreamOwned<ServerConnection, TcpStream>>;
pub type Client = BufReader<StreamOwned<ClientConnection, TcpStream>>;

const PIECE: usize = 64 * 1024;

pub fn accept(n: &Inner, sock: TcpStream) -> io::Result<Server> {
    sock.set_nodelay(true)?;
    sock.set_read_timeout(Some(Duration::from_secs(20)))?;
    sock.set_write_timeout(Some(Duration::from_secs(20)))?;
    let mut sock = sock;
    let mut c = ServerConnection::new(n.id.server.clone()).map_err(io::Error::other)?;
    while c.is_handshaking() {
        c.complete_io(&mut sock)?;
    }
    Ok(BufReader::with_capacity(PIECE, StreamOwned::new(c, sock)))
}

/// `expected`: the fingerprint the device must prove to have.
pub fn connect(n: &Inner, ip: IpAddr, port: u16, expected: Option<&str>, wait: Duration) -> io::Result<Client> {
    let mut sock = TcpStream::connect_timeout(&(ip, port).into(), wait)?;
    sock.set_nodelay(true)?;
    sock.set_read_timeout(Some(Duration::from_secs(5)))?;
    sock.set_write_timeout(Some(Duration::from_secs(20)))?;
    let config = n.id.client(expected).map_err(io::Error::other)?;
    let mut c = ClientConnection::new(config, ServerName::from(ip)).map_err(io::Error::other)?;
    while c.is_handshaking() {
        c.complete_io(&mut sock)?;
    }
    Ok(BufReader::with_capacity(PIECE, StreamOwned::new(c, sock)))
}

pub fn head(ip: IpAddr, port: u16, path: &str, length: u64) -> String {
    format!("POST {path} HTTP/1.1\r\nHost: {ip}:{port}\r\nConnection: close\r\nContent-Type: application/json\r\nContent-Length: {length}\r\n\r\n")
}

/// The status and the body of the answer.
pub fn answer(c: &mut Client) -> io::Result<(u16, Vec<u8>)> {
    loop {
        let h = Head::read(c)?;
        let status = h.status().ok_or_else(|| bad("status"))?;
        if status / 100 != 1 {
            let body = if status == 204 { Vec::new() } else { h.body(c, true)?.all(4 << 20)? };
            return Ok((status, body));
        }
    }
}

/// Posts a small message.
pub fn post(c: &mut Client, ip: IpAddr, port: u16, path: &str, body: &str) -> io::Result<()> {
    let w = c.get_mut();
    w.write_all(head(ip, port, path, body.len() as u64).as_bytes())?;
    w.write_all(body.as_bytes())?;
    w.flush()
}

/// Ends a connection so that the answer still arrives when the other side is in the middle of sending.
pub fn close(s: Server) {
    let mut s = s.into_inner();
    s.conn.send_close_notify();
    let _ = s.conn.write_tls(&mut s.sock);
    let _ = s.sock.shutdown(std::net::Shutdown::Write);
    let _ = s.sock.set_read_timeout(Some(Duration::from_millis(500)));
    let mut rest = [0; 4096];
    for _ in 0..256 {
        if !matches!(s.sock.read(&mut rest), Ok(n) if n > 0) {
            break;
        }
    }
}

/// Whether the other side hung up while it waits for an answer.
pub fn gone(s: &mut Server) -> bool {
    let s = s.get_mut();
    if s.sock.set_nonblocking(true).is_err() {
        return true;
    }
    let gone = loop {
        match s.conn.read_tls(&mut s.sock) {
            Ok(0) => break true,
            Ok(_) => match s.conn.process_new_packets() {
                Ok(state) if !state.peer_has_closed() => {}
                _ => break true,
            },
            Err(e) => break e.kind() != io::ErrorKind::WouldBlock,
        }
    };
    s.sock.set_nonblocking(false).is_err() || gone
}

pub fn peer(s: &Server) -> Option<String> {
    s.get_ref().conn.peer_certificates()?.first().map(|c| crate::identity::fingerprint(c))
}
