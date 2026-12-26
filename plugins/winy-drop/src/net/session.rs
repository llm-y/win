//! What is being received: one sender at a time, asked about first.
use crate::identity::token;
use crate::proto::Offered;
use crate::{Event, Inner, lock, tls};
use std::collections::HashMap;
use std::net::IpAddr;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::time::{Duration, Instant};

/// Nobody answered: the sender is told no.
const UNANSWERED: Duration = Duration::from_secs(180);
/// The sender went silent between two files.
const SILENT: Duration = Duration::from_secs(20);
const TRIES: u32 = 3;
/// After this many refusals in a row an address is not asked about again until the window is opened anew.
const REFUSALS: u32 = 3;

#[derive(Clone, Debug, PartialEq)]
pub struct Offer {
    pub id: String,
    pub from: String,
    pub files: Vec<(String, u64)>,
    pub bytes: u64,
}

enum State {
    Waiting,
    Arriving,
    Saved,
    Missing,
}

struct File {
    offered: Offered,
    token: String,
    state: State,
    tries: u32,
}

pub(crate) struct Session {
    pub id: String,
    pub ip: IpAddr,
    /// Where to tell the sender that the person here stopped it.
    back: (u16, String),
    answer: Option<bool>,
    active: bool,
    files: HashMap<String, File>,
    pub stop: Arc<AtomicBool>,
    pub done: Arc<AtomicU64>,
    pub total: u64,
    saved: Vec<PathBuf>,
    last: Instant,
}

pub(crate) enum Reply {
    /// The JSON for the sender: the session and a token per file.
    Yes(String),
    No(u16),
}

/// Asks the person and waits. `gone`: the sender hung up.
pub(crate) fn ask(n: &Inner, ip: IpAddr, info: &crate::proto::Info, files: Vec<Offered>, mut gone: impl FnMut() -> bool) -> Reply {
    if lock(&n.refused).get(&ip).is_some_and(|&c| c >= REFUSALS) {
        return Reply::No(403);
    }
    if lock(&n.outgoing).is_some() {
        return Reply::No(409); // one thing at a time
    }
    let bytes = files.iter().map(|f| f.size).sum();
    let mut names: Vec<_> = files.iter().map(|f| (crate::proto::shown(&crate::names::safe(&f.name).to_string_lossy()), f.size)).collect();
    names.sort();
    let offer = Offer { id: token(), from: info.alias.clone(), files: names, bytes };
    let (id, stop) = (offer.id.clone(), Arc::new(AtomicBool::new(false)));
    {
        let mut slot = lock(&n.incoming);
        if slot.is_some() {
            return Reply::No(409);
        }
        *slot = Some(Session {
            id: id.clone(), ip, back: (info.port, info.fingerprint.clone()), answer: None, active: false,
            files: files.into_iter().map(|f| (f.id.clone(), File { offered: f, token: token(), state: State::Waiting, tries: 0 })).collect(),
            stop: stop.clone(), done: Arc::default(), total: bytes, saved: Vec::new(), last: Instant::now(),
        });
    }
    n.tell(Event::Offer(offer));
    let since = Instant::now();
    let answer = loop {
        std::thread::sleep(Duration::from_millis(50));
        let said = lock(&n.incoming).as_ref().and_then(|s| s.answer);
        if stop.load(Ordering::Relaxed) || n.stopped() || since.elapsed() > UNANSWERED || gone() {
            break None;
        }
        if said.is_some() {
            break said;
        }
    };
    let mut slot = lock(&n.incoming);
    if answer == Some(true) {
        if let Some(s) = slot.as_mut() {
            (s.active, s.last) = (true, Instant::now());
            let tokens: serde_json::Map<_, _> = s.files.iter().map(|(id, f)| (id.clone(), f.token.clone().into())).collect();
            lock(&n.refused).remove(&ip);
            return Reply::Yes(serde_json::json!({ "sessionId": id, "files": tokens }).to_string());
        }
    }
    *slot = None;
    drop(slot);
    match answer {
        Some(_) => *lock(&n.refused).entry(ip).or_insert(0) += 1,
        None => n.tell(Event::OfferGone),
    }
    Reply::No(403)
}

pub(crate) fn answer(n: &Inner, id: &str, yes: bool) {
    if let Some(s) = lock(&n.incoming).as_mut().filter(|s| s.id == id && !s.active) {
        s.answer = Some(yes);
    }
}

pub(crate) struct Upload {
    pub file: Offered,
    pub stop: Arc<AtomicBool>,
    pub done: Arc<AtomicU64>,
    pub total: u64,
}

/// The file that may be written now: right session, sender, file and token, and not already here.
pub(crate) fn begin(n: &Inner, ip: IpAddr, session: &str, file: &str, token: &str) -> Option<Upload> {
    let mut slot = lock(&n.incoming);
    let s = slot.as_mut().filter(|s| s.active && s.id == session && s.ip == ip)?;
    let f = s.files.get_mut(file).filter(|f| f.token == token && matches!(f.state, State::Waiting))?;
    f.state = State::Arriving;
    f.tries += 1;
    s.last = Instant::now();
    Some(Upload { file: f.offered.clone(), stop: s.stop.clone(), done: s.done.clone(), total: s.total })
}

pub(crate) fn finish(n: &Inner, session: &str, file: &str, saved: Option<PathBuf>) {
    let mut slot = lock(&n.incoming);
    let Some(s) = slot.as_mut().filter(|s| s.id == session) else { return };
    s.last = Instant::now();
    if let Some(f) = s.files.get_mut(file) {
        f.state = match saved {
            Some(p) => { s.saved.push(p); State::Saved }
            None if f.tries < TRIES => State::Waiting, // the sender may try again
            None => State::Missing,
        };
    }
    drop(slot);
    tidy(n);
}

/// Ends the session when everything is here, it was stopped, or the sender went silent.
pub(crate) fn tidy(n: &Inner) {
    let mut slot = lock(&n.incoming);
    let Some(s) = slot.as_ref().filter(|s| s.active) else { return };
    let count = |f: fn(&State) -> bool| s.files.values().filter(|x| f(&x.state)).count();
    let (waiting, arriving) = (count(|s| matches!(s, State::Waiting)), count(|s| matches!(s, State::Arriving)));
    let stopped = s.stop.load(Ordering::Relaxed);
    if arriving > 0 || (!stopped && waiting > 0 && s.last.elapsed() < SILENT) {
        return;
    }
    let Some(s) = slot.take() else { return };
    drop(slot);
    n.tell(Event::Received { missing: s.files.len() - s.saved.len(), files: s.saved, stopped });
}

/// The person here stops it.
pub(crate) fn stop(n: &Arc<Inner>) {
    let Some((ip, port, fp, id)) = lock(&n.incoming).as_ref().filter(|s| s.active).map(|s| {
        s.stop.store(true, Ordering::Relaxed);
        (s.ip, s.back.0, s.back.1.clone(), s.id.clone())
    }) else { return };
    let n = n.clone();
    std::thread::spawn(move || cancel(&n, ip, port, &fp, &id));
}

/// Tells the other side that session `id` is over.
pub(crate) fn cancel(n: &Inner, ip: IpAddr, port: u16, fp: &str, id: &str) {
    if let Ok(mut c) = tls::connect(n, ip, port, Some(fp), Duration::from_secs(2)) {
        let path = format!("/api/localsend/v2/cancel?sessionId={}", crate::http::escape(id));
        let _ = tls::post(&mut c, ip, port, &path, "").and_then(|()| tls::answer(&mut c));
    }
}

/// The sender at `ip` stops it. It does not know the id before its offer was answered.
pub(crate) fn cancelled(n: &Inner, ip: IpAddr, id: Option<&str>) -> bool {
    let slot = lock(&n.incoming);
    let Some(s) = slot.as_ref().filter(|s| s.ip == ip && match id { Some(id) => id == s.id, None => !s.active }) else { return false };
    s.stop.store(true, Ordering::Relaxed);
    true
}
