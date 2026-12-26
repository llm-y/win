//! Sends and receives files on the local network, in the language of LocalSend (protocol v2). Always encrypted, no server in
//! between, nothing is written before the person said yes. No Windows call here: `tests/` runs it on any system.
mod discover;
mod http;
mod identity;
mod names;
pub mod proto;
mod save;
mod send;
mod server;
mod session;
mod tls;

pub use proto::Kind;
pub use send::SendError;
pub use session::Offer;

use identity::Identity;
use std::collections::{HashMap, HashSet};
use std::net::{IpAddr, Ipv4Addr, TcpListener};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};

pub struct Config {
    /// The name others see.
    pub alias: String,
    /// Where received files go.
    pub dir: PathBuf,
    /// 0 = any free one (tests).
    pub port: u16,
    /// Look for others and be found.
    pub discover: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Device {
    pub alias: String,
    pub model: String,
    pub kind: Kind,
    pub ip: IpAddr,
    pub port: u16,
    pub fingerprint: String,
}

#[derive(Clone, Debug)]
pub enum Event {
    /// The list of devices changed.
    Devices,
    /// Somebody wants to send: answer with `Node::answer`.
    Offer(Offer),
    /// The sender took the offer back, or nobody answered it.
    OfferGone,
    Receiving { done: u64, total: u64 },
    /// `stopped`: by one of the two people, before the end.
    Received { files: Vec<PathBuf>, missing: usize, stopped: bool },
    Sending { done: u64, total: u64 },
    Sent(Result<usize, SendError>),
}

struct Seen {
    device: Device,
    at: Instant,
}

pub(crate) struct Inner {
    config: Config,
    id: Identity,
    port: u16,
    events: Box<dyn Fn(Event) + Send + Sync>,
    devices: Mutex<Vec<Seen>>,
    asking: Mutex<HashSet<IpAddr>>,
    incoming: Mutex<Option<session::Session>>,
    outgoing: Mutex<Option<send::Outgoing>>,
    refused: Mutex<HashMap<IpAddr, u32>>,
    open: AtomicUsize,
    stop: AtomicBool,
}

/// A thread that panicked must not take the others along.
pub(crate) fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

pub struct Node(Arc<Inner>);

impl Node {
    /// Err: the port is taken (another LocalSend is open) or there is no network at all.
    pub fn start(config: Config, events: impl Fn(Event) + Send + Sync + 'static) -> Result<Node, String> {
        let listener = TcpListener::bind((Ipv4Addr::UNSPECIFIED, config.port)).map_err(|e| e.to_string())?;
        let port = listener.local_addr().map_err(|e| e.to_string())?.port();
        let inner = Arc::new(Inner {
            id: Identity::new()?,
            port,
            events: Box::new(events),
            devices: Mutex::default(),
            asking: Mutex::default(),
            incoming: Mutex::default(),
            outgoing: Mutex::default(),
            refused: Mutex::default(),
            open: AtomicUsize::new(0),
            stop: AtomicBool::new(false),
            config,
        });
        let n = inner.clone();
        std::thread::spawn(move || server::run(&n, &listener));
        let n = inner.clone();
        std::thread::spawn(move || {
            while !n.stopped() {
                session::tidy(&n);
                std::thread::sleep(Duration::from_millis(500));
            }
        });
        if inner.config.discover {
            discover::start(&inner);
        }
        Ok(Node(inner))
    }

    pub fn port(&self) -> u16 {
        self.0.port
    }

    pub fn fingerprint(&self) -> &str {
        &self.0.id.fingerprint
    }

    pub fn devices(&self) -> Vec<Device> {
        lock(&self.0.devices).iter().map(|s| s.device.clone()).collect()
    }

    /// Asks every address of the local network, for networks that swallow announcements.
    pub fn search(&self) {
        discover::search(&self.0);
    }

    /// Asks one address whether a device is there, and lists it if so.
    pub fn look_at(&self, ip: IpAddr, port: u16) -> bool {
        discover::ask(&self.0, ip, port, None)
    }

    pub fn answer(&self, offer: &str, yes: bool) {
        session::answer(&self.0, offer, yes);
    }

    pub fn stop_receiving(&self) {
        session::stop(&self.0);
    }

    /// Err at once if something is being sent already; the rest comes as `Event::Sent`.
    pub fn send(&self, to: &Device, files: Vec<PathBuf>) -> Result<(), SendError> {
        send::start(&self.0, to, files)
    }

    pub fn stop_sending(&self) {
        send::stop(&self.0);
    }
}

impl Drop for Node {
    fn drop(&mut self) {
        self.stop_sending();
        self.stop_receiving();
        self.0.stop.store(true, Ordering::Relaxed);
        let _ = std::net::TcpStream::connect_timeout(&(Ipv4Addr::LOCALHOST, self.0.port).into(), Duration::from_millis(200)); // wakes accept()
    }
}

impl Inner {
    fn stopped(&self) -> bool {
        self.stop.load(Ordering::Relaxed)
    }

    fn tell(&self, e: Event) {
        (self.events)(e);
    }

    fn me(&self) -> serde_json::Value {
        proto::me(&self.config.alias, &self.id.fingerprint, self.port)
    }

    /// `d` proved who it is just now.
    fn seen(&self, d: Device) {
        if d.fingerprint == self.id.fingerprint {
            return;
        }
        let mut list = lock(&self.devices);
        let at = Instant::now();
        let full = list.len() >= 100;
        let changed = match list.iter_mut().find(|s| s.device.fingerprint == d.fingerprint) {
            Some(s) => {
                s.at = at;
                std::mem::replace(&mut s.device, d.clone()) != d
            }
            None if full => false,
            None => {
                list.push(Seen { device: d, at });
                true
            }
        };
        drop(list);
        if changed {
            self.tell(Event::Devices);
        }
    }
}
