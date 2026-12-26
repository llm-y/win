//! Sends files: asks the other device, waits for its person, then uploads one file after the other.
use crate::{Device, Event, Inner, lock, proto, session, tls};
use std::fs::File;
use std::io::{self, Read, Write};
use std::net::{IpAddr, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SendError {
    /// Something is being sent already.
    Already,
    NothingToSend,
    TooMany,
    Unreachable,
    Declined,
    /// It receives from somebody else.
    Busy,
    /// It asks for a PIN.
    Pin,
    Stopped,
    /// This file cannot be read.
    File(String),
    Failed,
}

pub(crate) struct Outgoing {
    ip: IpAddr,
    /// "" until the other side said yes.
    id: String,
    stop: Arc<AtomicBool>,
    sock: Option<TcpStream>,
}

struct Item {
    path: PathBuf,
    name: String,
    size: u64,
}

/// The files, and those inside the folders. Links inside folders are left out: they may lead anywhere.
fn collect(paths: &[PathBuf]) -> Result<Vec<Item>, SendError> {
    fn walk(path: &Path, name: String, top: bool, out: &mut Vec<Item>) -> Result<(), SendError> {
        let failed = || SendError::File(name.clone());
        let m = if top { path.metadata() } else { path.symlink_metadata() }.map_err(|_| failed())?;
        if m.is_dir() {
            for e in path.read_dir().map_err(|_| failed())? {
                let e = e.map_err(|_| failed())?;
                walk(&e.path(), format!("{name}/{}", e.file_name().to_string_lossy()), false, out)?;
            }
        } else if m.is_file() {
            if out.len() >= proto::MOST_FILES {
                return Err(SendError::TooMany);
            }
            out.push(Item { path: path.into(), name, size: m.len() });
        }
        Ok(())
    }
    let mut out = Vec::new();
    for p in paths {
        let name = p.file_name().map_or_else(|| "files".into(), |n| n.to_string_lossy().into_owned());
        walk(p, name, true, &mut out)?;
    }
    if out.is_empty() { Err(SendError::NothingToSend) } else { Ok(out) }
}

pub(crate) fn start(n: &Arc<Inner>, to: &Device, paths: Vec<PathBuf>) -> Result<(), SendError> {
    let stop = Arc::new(AtomicBool::new(false));
    {
        let mut out = lock(&n.outgoing);
        if out.is_some() {
            return Err(SendError::Already);
        }
        *out = Some(Outgoing { ip: to.ip, id: String::new(), stop: stop.clone(), sock: None });
    }
    let (n, to) = (n.clone(), to.clone());
    std::thread::spawn(move || {
        let r = run(&n, &to, &paths, &stop);
        let id = lock(&n.outgoing).take().map(|o| o.id).unwrap_or_default();
        let r = if stop.load(Ordering::Relaxed) { Err(SendError::Stopped) } else { r };
        n.tell(Event::Sent(r.clone()));
        if !id.is_empty() && r.is_err() {
            session::cancel(&n, to.ip, to.port, &to.fingerprint, &id);
        }
    });
    Ok(())
}

/// Remembers the connection, so that stopping does not wait for the other side.
fn connect(n: &Inner, to: &Device, stop: &AtomicBool) -> Result<tls::Client, SendError> {
    let c = tls::connect(n, to.ip, to.port, Some(&to.fingerprint), Duration::from_secs(5)).map_err(|_| SendError::Unreachable)?;
    if let Some(o) = lock(&n.outgoing).as_mut() {
        o.sock = c.get_ref().sock.try_clone().ok();
    }
    if stop.load(Ordering::Relaxed) { Err(SendError::Stopped) } else { Ok(c) }
}

fn run(n: &Inner, to: &Device, paths: &[PathBuf], stop: &AtomicBool) -> Result<usize, SendError> {
    let failed = |_: io::Error| SendError::Failed;
    let items = collect(paths)?;
    let list: Vec<_> = items.iter().map(|i| (i.name.clone(), i.size)).collect();
    let mut c = connect(n, to, stop)?;
    // a person has to answer
    c.get_ref().sock.set_read_timeout(Some(Duration::from_secs(600))).map_err(failed)?;
    tls::post(&mut c, to.ip, to.port, "/api/localsend/v2/prepare-upload", &proto::offer(n.me(), &list)).map_err(failed)?;
    let (status, body) = tls::answer(&mut c).map_err(failed)?;
    drop(c);
    let (id, tokens) = match status {
        200 => proto::parse_accepted(&body).ok_or(SendError::Failed)?,
        204 => return Ok(items.len()), // it needs no more than the offer (a short text)
        401 => return Err(SendError::Pin),
        403 => return Err(SendError::Declined),
        409 | 429 => return Err(SendError::Busy),
        _ => return Err(SendError::Failed),
    };
    if let Some(o) = lock(&n.outgoing).as_mut() {
        o.id = id.clone();
    }
    let wanted: Vec<_> = tokens.iter().filter_map(|(i, t)| Some((items.get(*i)?, *i, t))).collect();
    let total = wanted.iter().map(|w| w.0.size).sum();
    let mut done = 0;
    n.tell(Event::Sending { done, total });
    for (item, i, token) in &wanted {
        let path = format!("/api/localsend/v2/upload?sessionId={}&fileId={i}&token={}", crate::http::escape(&id), crate::http::escape(token));
        upload(n, to, item, &path, stop, &mut done, total)?;
    }
    Ok(wanted.len())
}

fn upload(n: &Inner, to: &Device, item: &Item, path: &str, stop: &AtomicBool, done: &mut u64, total: u64) -> Result<(), SendError> {
    let unreadable = |_: io::Error| SendError::File(item.name.clone());
    let failed = |_: io::Error| SendError::Failed;
    let mut file = File::open(&item.path).map_err(unreadable)?.take(item.size);
    let mut c = connect(n, to, stop)?;
    let head = tls::head(to.ip, to.port, path, item.size).replace("application/json", "application/octet-stream");
    c.get_mut().write_all(head.as_bytes()).map_err(failed)?;
    let (mut buf, mut left, mut told) = (vec![0; 128 * 1024], item.size, Instant::now());
    while left > 0 {
        let len = file.read(&mut buf).map_err(unreadable)?;
        if len == 0 {
            return Err(SendError::File(item.name.clone())); // it became shorter while it was sent
        }
        if c.get_mut().write_all(&buf[..len]).is_err() {
            return Err(SendError::Failed);
        }
        left -= len as u64;
        *done += len as u64;
        if told.elapsed() > Duration::from_millis(100) {
            told = Instant::now();
            n.tell(Event::Sending { done: *done, total });
        }
        if stop.load(Ordering::Relaxed) {
            return Err(SendError::Stopped);
        }
    }
    c.get_mut().flush().map_err(failed)?;
    c.get_ref().sock.set_read_timeout(Some(Duration::from_secs(60))).map_err(failed)?; // it may still be writing to a slow disk
    match tls::answer(&mut c) {
        Ok((200 | 204, _)) => Ok(()),
        _ => Err(SendError::Failed),
    }
}

pub(crate) fn stop(n: &Inner) {
    if let Some(o) = lock(&n.outgoing).as_ref() {
        o.stop.store(true, Ordering::Relaxed);
        if let Some(s) = &o.sock {
            let _ = s.shutdown(std::net::Shutdown::Both);
        }
    }
}

/// The receiver stops it.
pub(crate) fn cancelled(n: &Inner, ip: IpAddr, id: &str) -> bool {
    let ours = lock(&n.outgoing).as_ref().is_some_and(|o| o.ip == ip && !id.is_empty() && o.id == id);
    if ours {
        stop(n);
    }
    ours
}
