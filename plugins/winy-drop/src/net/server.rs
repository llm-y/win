//! Answers the requests of other devices.
use crate::http::{Head, query, respond};
use crate::session::{self, Reply};
use crate::{Device, Event, Inner, discover, proto, save, send, tls};
use std::io::Read;
use std::net::{IpAddr, TcpListener};
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};

/// Connections at once: a phone sends a few files side by side.
const OPEN: usize = 32;
const SMALL: u64 = 64 * 1024;
/// An offer of thousands of files, with previews.
const OFFER: u64 = 16 << 20;

struct Slot(Arc<Inner>);
impl Drop for Slot {
    fn drop(&mut self) {
        self.0.open.fetch_sub(1, Ordering::Relaxed);
    }
}

pub(crate) fn run(n: &Arc<Inner>, listener: &TcpListener) {
    loop {
        let r = listener.accept();
        if n.stopped() {
            return;
        }
        let Ok((sock, from)) = r else {
            std::thread::sleep(Duration::from_millis(100));
            continue;
        };
        if n.open.fetch_add(1, Ordering::Relaxed) >= OPEN {
            n.open.fetch_sub(1, Ordering::Relaxed);
            continue;
        }
        let slot = Slot(n.clone());
        std::thread::spawn(move || {
            if let Ok(mut s) = tls::accept(&slot.0, sock) {
                let _ = handle(&slot.0, &mut s, from.ip());
                tls::close(s);
            }
        });
    }
}

fn handle(n: &Arc<Inner>, s: &mut tls::Server, ip: IpAddr) -> std::io::Result<()> {
    let head = Head::read(s)?;
    let mut words = head.first.split(' ');
    let (method, target) = (words.next().unwrap_or_default(), words.next().unwrap_or_default());
    let (path, q) = target.split_once('?').unwrap_or((target, ""));
    let proven = tls::peer(s);
    let (status, json) = match (method, path) {
        ("GET", "/api/localsend/v2/info") => (200, Some(n.me().to_string())),
        ("POST", "/api/localsend/v2/register") => {
            let body = head.body(s, false)?.all(SMALL)?;
            register(n, ip, proven, &body);
            (200, Some(n.me().to_string()))
        }
        ("POST", "/api/localsend/v2/prepare-upload") => {
            let body = head.body(s, false)?.all(OFFER)?;
            match proto::parse_offer(&body) {
                None => (400, None),
                // a device that shows a certificate may not call itself another one
                Some((info, _)) if proven.as_ref().is_some_and(|p| *p != info.fingerprint) => (403, None),
                Some((info, files)) => match session::ask(n, ip, &info, files, || tls::gone(s)) {
                    Reply::Yes(json) => (200, Some(json)),
                    Reply::No(status) => (status, None),
                },
            }
        }
        ("POST", "/api/localsend/v2/upload") => (upload(n, s, &head, ip, q)?, None),
        ("POST", "/api/localsend/v2/cancel") => {
            let id = query(q, "sessionId");
            let known = session::cancelled(n, ip, id.as_deref()) || id.is_some_and(|id| send::cancelled(n, ip, &id));
            (if known { 200 } else { 403 }, None)
        }
        _ => (404, None),
    };
    respond(s.get_mut(), status, json.as_deref())
}

fn register(n: &Arc<Inner>, ip: IpAddr, proven: Option<String>, body: &[u8]) {
    let Some(info) = serde_json::from_slice(body).ok().and_then(|v| proto::Info::parse(&v)).filter(|i| i.https) else { return };
    match proven {
        Some(p) if p == info.fingerprint => n.seen(Device { alias: info.alias, model: info.model, kind: info.kind, ip, port: info.port, fingerprint: p }),
        Some(_) => {}
        // no certificate shown: ask it at its own address
        None => discover::ask_soon(n, ip, info.port, info.fingerprint),
    }
}

fn upload(n: &Arc<Inner>, s: &mut tls::Server, head: &Head, ip: IpAddr, q: &str) -> std::io::Result<u16> {
    let (Some(id), Some(file), Some(token)) = (query(q, "sessionId"), query(q, "fileId"), query(q, "token")) else { return Ok(400) };
    let Some(up) = session::begin(n, ip, &id, &file, &token) else { return Ok(403) };
    let (mut mine, mut told) = (0, Instant::now());
    let r = head.body(s, false).map_err(|_| save::Failed::Other).and_then(|mut body| {
        save::save(&n.config.dir, &up.file.name, up.file.size, up.file.sha256.as_deref(), &mut body, |len| {
            mine += len;
            let done = up.done.fetch_add(len, Ordering::Relaxed) + len;
            if told.elapsed() > Duration::from_millis(100) {
                told = Instant::now();
                n.tell(Event::Receiving { done, total: up.total });
            }
            !up.stop.load(Ordering::Relaxed) && !n.stopped()
        }).inspect(|_| { let _ = body.read(&mut [0]); }) // the end mark of a body in chunks
    });
    if r.is_err() {
        up.done.fetch_sub(mine, Ordering::Relaxed);
    }
    let status = match &r { Ok(_) => 200, Err(save::Failed::Checksum) => 422, Err(_) => 500 };
    session::finish(n, &id, &file, r.ok());
    Ok(status)
}
