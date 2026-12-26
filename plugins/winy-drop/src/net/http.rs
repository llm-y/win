//! As much HTTP/1.1 as the LocalSend protocol needs: one request per connection, bodies with a length or in chunks.
use std::io::{self, BufRead, Read, Write};

const HEAD_MAX: u64 = 16 * 1024;

pub struct Head {
    /// "POST /path HTTP/1.1" or "HTTP/1.1 200 OK"
    pub first: String,
    headers: Vec<(String, String)>,
}

pub fn bad(why: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, why)
}

impl Head {
    pub fn read(r: &mut impl BufRead) -> io::Result<Head> {
        let mut r = r.take(HEAD_MAX);
        let mut line = || {
            let mut l = Vec::new();
            r.read_until(b'\n', &mut l)?;
            if l.pop() != Some(b'\n') {
                return Err(bad("cut off or too long"));
            }
            if l.last() == Some(&b'\r') {
                l.pop();
            }
            String::from_utf8(l).map_err(|_| bad("not text"))
        };
        let first = line()?;
        let mut headers = Vec::new();
        loop {
            let l = line()?;
            if l.is_empty() {
                return Ok(Head { first, headers });
            }
            let (k, v) = l.split_once(':').ok_or_else(|| bad("header"))?;
            headers.push((k.to_ascii_lowercase(), v.trim().to_string()));
        }
    }

    pub fn get(&self, name: &str) -> Option<&str> {
        self.headers.iter().find(|(k, _)| k == name).map(|(_, v)| v.as_str())
    }

    /// The body that follows this head. `to_end`: without a length it goes on until the connection ends (a response).
    pub fn body<'a, R: BufRead>(&self, r: &'a mut R, to_end: bool) -> io::Result<Body<'a, R>> {
        let kind = match (self.get("transfer-encoding"), self.get("content-length")) {
            (Some(t), None) if t.eq_ignore_ascii_case("chunked") => Kind::Chunked { left: 0, first: true },
            (None, Some(n)) => Kind::Length(n.parse().map_err(|_| bad("length"))?),
            (None, None) if to_end => Kind::ToEnd,
            (None, None) => Kind::Length(0),
            _ => return Err(bad("two lengths")), // a classic way to smuggle a second request
        };
        Ok(Body { r, kind })
    }

    pub fn status(&self) -> Option<u16> {
        self.first.strip_prefix("HTTP/1.")?.split(' ').nth(1)?.parse().ok()
    }
}

enum Kind {
    Length(u64),
    Chunked { left: u64, first: bool },
    ToEnd,
    Over,
}

pub struct Body<'a, R> {
    r: &'a mut R,
    kind: Kind,
}

impl<R: BufRead> Body<'_, R> {
    fn line(&mut self) -> io::Result<String> {
        let mut l = String::new();
        (&mut *self.r).take(1024).read_line(&mut l)?;
        if !l.ends_with('\n') {
            return Err(bad("chunk"));
        }
        Ok(l.trim_end().to_string())
    }

    pub fn all(mut self, max: u64) -> io::Result<Vec<u8>> {
        let mut out = Vec::new();
        (&mut self).take(max + 1).read_to_end(&mut out)?;
        if out.len() as u64 > max { Err(bad("too big")) } else { Ok(out) }
    }
}

impl<R: BufRead> Read for Body<'_, R> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        if buf.is_empty() {
            return Ok(0);
        }
        if let Kind::Chunked { left: 0, first } = self.kind {
            if !first && !self.line()?.is_empty() {
                return Err(bad("chunk end"));
            }
            let l = self.line()?;
            let left = u64::from_str_radix(l.split(';').next().unwrap_or_default().trim(), 16).map_err(|_| bad("chunk size"))?;
            self.kind = Kind::Chunked { left, first: false };
            if left == 0 {
                while !self.line()?.is_empty() {} // trailers
                self.kind = Kind::Over;
            }
        }
        let left = match self.kind {
            Kind::Length(n) => n,
            Kind::Chunked { left, .. } => left,
            Kind::ToEnd => return self.r.read(buf),
            Kind::Over => 0,
        };
        if left == 0 {
            return Ok(0);
        }
        let max = buf.len().min(usize::try_from(left).unwrap_or(usize::MAX));
        let n = self.r.read(&mut buf[..max])?;
        if n == 0 {
            return Err(io::ErrorKind::UnexpectedEof.into());
        }
        match &mut self.kind {
            Kind::Length(l) | Kind::Chunked { left: l, .. } => *l -= n as u64,
            _ => {}
        }
        Ok(n)
    }
}

pub fn respond(w: &mut impl Write, status: u16, json: Option<&str>) -> io::Result<()> {
    let reason = match status { 200 => "OK", 204 => "No Content", 403 => "Forbidden", 404 => "Not Found", 409 => "Conflict", 422 => "Unprocessable Entity", 429 => "Too Many Requests", 500 => "Internal Server Error", _ => "Bad Request" };
    let mut m = format!("HTTP/1.1 {status} {reason}\r\nConnection: close\r\n");
    if status != 204 {
        m += &format!("Content-Length: {}\r\n", json.map_or(0, str::len));
    }
    if json.is_some() {
        m += "Content-Type: application/json\r\n";
    }
    m += "\r\n";
    m += json.unwrap_or_default();
    w.write_all(m.as_bytes())?;
    w.flush()
}

fn unescape(s: &str) -> Option<String> {
    let b = s.as_bytes();
    let (mut out, mut i) = (Vec::with_capacity(b.len()), 0);
    while i < b.len() {
        match b[i] {
            b'%' => {
                let h = b.get(i + 1..i + 3).and_then(|h| std::str::from_utf8(h).ok())?;
                out.push(u8::from_str_radix(h, 16).ok()?);
                i += 2;
            }
            b'+' => out.push(b' '),
            c => out.push(c),
        }
        i += 1;
    }
    String::from_utf8(out).ok()
}

pub fn escape(s: &str) -> String {
    s.bytes().map(|b| if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) { (b as char).to_string() } else { format!("%{b:02X}") }).collect()
}

/// The value of `name` in "a=1&b=2".
pub fn query(q: &str, name: &str) -> Option<String> {
    q.split('&').filter_map(|p| p.split_once('=')).find(|(k, _)| *k == name).and_then(|(_, v)| unescape(v))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(text: &str) -> io::Result<(String, Vec<u8>)> {
        let mut r = io::BufReader::with_capacity(7, text.as_bytes());
        let h = Head::read(&mut r)?;
        let b = h.body(&mut r, false)?.all(100)?;
        Ok((h.first, b))
    }

    #[test]
    fn bodies_with_a_length_and_in_chunks() {
        assert_eq!(read("POST /a HTTP/1.1\r\nContent-Length: 5\r\n\r\nhelloREST").unwrap().1, b"hello");
        assert_eq!(read("POST /a HTTP/1.1\r\nTransfer-Encoding: chunked\r\n\r\n5\r\nhello\r\n6;x=1\r\n world\r\n0\r\n\r\n").unwrap().1, b"hello world");
        assert_eq!(read("GET / HTTP/1.1\r\n\r\n").unwrap().1, b"");
    }

    #[test]
    fn what_is_cut_off_or_wrong_is_an_error() {
        for bad in [
            "POST /a HTTP/1.1\r\nContent-Length: 9\r\n\r\nhello",
            "POST /a HTTP/1.1\r\nTransfer-Encoding: chunked\r\n\r\n5\r\nhel",
            "POST /a HTTP/1.1\r\nTransfer-Encoding: chunked\r\n\r\n5\r\nhelloX\r\n0\r\n\r\n",
            "POST /a HTTP/1.1\r\nTransfer-Encoding: chunked\r\nContent-Length: 5\r\n\r\nhello",
            "POST /a HTTP/1.1\r\nContent-Length: -1\r\n\r\n",
            "POST /a HTTP/1.1\r\nContent-Length: 101\r\n\r\n",
            "POST /a HTTP/1.1\r\n",
            "",
        ] {
            assert!(read(bad).is_err(), "{bad:?}");
        }
        assert!(read(&format!("GET / HTTP/1.1\r\nA: {}\r\n\r\n", "x".repeat(20_000))).is_err());
    }

    #[test]
    fn queries_are_escaped_and_read_back() {
        let q = format!("sessionId=a-1&fileId={}", escape("ä b/&=%"));
        assert_eq!(query(&q, "fileId").as_deref(), Some("ä b/&=%"));
        assert_eq!(query(&q, "token"), None);
        assert_eq!(query("x=%zz", "x"), None);
    }
}
