//! Finds other devices: announcements to the multicast group, and on request a question to every address of the network.
//! A device is listed only after it proved over an encrypted connection that it is the one it says.
use crate::{Device, Event, Inner, lock, proto, tls};
use socket2::{Domain, Protocol, Socket, Type};
use std::net::{IpAddr, Ipv4Addr, SocketAddr, UdpSocket};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

/// Each one that is there answers an announcement, so one that does not is gone.
const EVERY: Duration = Duration::from_secs(8);
const GONE: Duration = Duration::from_secs(30);
/// Questions at once.
const ASKING: usize = 24;

fn cards() -> Vec<Ipv4Addr> {
    let all = if_addrs::get_if_addrs().unwrap_or_default();
    all.into_iter().filter(|i| !i.is_loopback()).filter_map(|i| match i.ip() { IpAddr::V4(ip) => Some(ip), _ => None }).collect()
}

fn listener() -> std::io::Result<UdpSocket> {
    let s = Socket::new(Domain::IPV4, Type::DGRAM, Some(Protocol::UDP))?;
    s.set_reuse_address(true)?;
    s.bind(&SocketAddr::from((Ipv4Addr::UNSPECIFIED, proto::PORT)).into())?;
    s.set_read_timeout(Some(Duration::from_millis(500)))?;
    Ok(s.into())
}

fn announce(n: &Inner, cards: &[Ipv4Addr]) {
    let mut m = n.me();
    m["announce"] = true.into();
    let text = m.to_string();
    for ip in cards {
        let send = || -> std::io::Result<()> {
            let s = Socket::new(Domain::IPV4, Type::DGRAM, Some(Protocol::UDP))?;
            s.bind(&SocketAddr::from((*ip, 0)).into())?;
            s.set_multicast_if_v4(ip)?;
            s.send_to(text.as_bytes(), &SocketAddr::from((proto::GROUP, proto::PORT)).into())?;
            Ok(())
        };
        let _ = send(); // a card without a network must not stop the others
    }
}

pub(crate) fn start(n: &Arc<Inner>) {
    let hear = listener().ok().map(Arc::new);
    if let Some(s) = hear.clone() {
        let n = n.clone();
        std::thread::spawn(move || {
            let mut buf = [0; 4096];
            while !n.stopped() {
                match s.recv_from(&mut buf) {
                    Ok((len, from)) => heard(&n, from.ip(), &buf[..len]),
                    Err(e) if matches!(e.kind(), std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut) => {}
                    Err(_) => std::thread::sleep(Duration::from_millis(200)),
                }
            }
        });
    }
    let n = n.clone();
    std::thread::spawn(move || {
        let mut joined: Vec<Ipv4Addr> = Vec::new();
        for round in 0u32.. {
            // the PC may join a Wi-Fi while the window is open
            let now = cards();
            if let Some(s) = &hear {
                joined.retain(|c| now.contains(c));
                for c in &now {
                    if !joined.contains(c) && s.join_multicast_v4(&proto::GROUP, c).is_ok() {
                        joined.push(*c);
                    }
                }
            }
            announce(&n, &now);
            forget(&n);
            let wait = if round < 3 { Duration::from_millis(700) } else { EVERY }; // a single datagram is easily lost
            let step = Duration::from_millis(100);
            for _ in 0..wait.as_millis() / step.as_millis() {
                if n.stopped() {
                    return;
                }
                std::thread::sleep(step);
            }
        }
    });
}

/// Asks those that were silent for a while directly, and drops those that stay silent.
fn forget(n: &Arc<Inner>) {
    let mut list = lock(&n.devices);
    let before = list.len();
    list.retain(|s| s.at.elapsed() < GONE);
    let changed = list.len() != before;
    let silent: Vec<Device> = list.iter().filter(|s| s.at.elapsed() > EVERY + Duration::from_secs(2)).map(|s| s.device.clone()).collect();
    drop(list);
    if changed {
        n.tell(Event::Devices);
    }
    for d in silent {
        ask_soon(n, d.ip, d.port, d.fingerprint);
    }
}

fn heard(n: &Arc<Inner>, ip: IpAddr, text: &[u8]) {
    let Some(i) = serde_json::from_slice(text).ok().and_then(|v| proto::Info::parse(&v)) else { return };
    if i.https && i.fingerprint != n.id.fingerprint {
        ask_soon(n, ip, i.port, i.fingerprint);
    }
}

pub(crate) fn ask_soon(n: &Arc<Inner>, ip: IpAddr, port: u16, fingerprint: String) {
    {
        let mut asking = lock(&n.asking);
        if asking.len() >= ASKING || !asking.insert(ip) {
            return;
        }
    }
    let n = n.clone();
    std::thread::spawn(move || {
        ask(&n, ip, port, Some(&fingerprint));
        lock(&n.asking).remove(&ip);
    });
}

/// Introduces this PC to `ip` and lists the device that answers. `expected`: it must prove to be this one.
pub(crate) fn ask(n: &Inner, ip: IpAddr, port: u16, expected: Option<&str>) -> bool {
    let talk = || -> std::io::Result<Option<Device>> {
        let mut c = tls::connect(n, ip, port, expected, Duration::from_millis(if expected.is_some() { 3000 } else { 700 }))?;
        let proven = c.get_ref().conn.peer_certificates().and_then(|c| c.first()).map(|c| crate::identity::fingerprint(c));
        tls::post(&mut c, ip, port, "/api/localsend/v2/register", &n.me().to_string())?;
        let (status, body) = tls::answer(&mut c)?;
        let info = serde_json::from_slice(&body).ok().and_then(|v| proto::Info::parse(&v));
        // the connection says who it is, not the text
        Ok(info.filter(|_| status == 200).zip(proven).map(|(i, fingerprint)| Device { alias: i.alias, model: i.model, kind: i.kind, ip, port, fingerprint }))
    };
    match talk() {
        Ok(Some(d)) => { n.seen(d); true }
        _ => false,
    }
}

/// Every address next to this PC's own, on private networks only.
pub(crate) fn search(n: &Arc<Inner>) {
    let mine = cards();
    let all: Vec<Ipv4Addr> = mine.iter().filter(|c| c.is_private()).take(3)
        .flat_map(|c| { let [a, b, d, _] = c.octets(); (1..255).map(move |e| Ipv4Addr::new(a, b, d, e)) })
        .filter(|ip| !mine.contains(ip)).collect();
    let (all, next) = (Arc::new(all), Arc::new(AtomicUsize::new(0)));
    for _ in 0..32 {
        let (n, all, next) = (n.clone(), all.clone(), next.clone());
        std::thread::spawn(move || {
            while let Some(ip) = all.get(next.fetch_add(1, Ordering::Relaxed)).filter(|_| !n.stopped()) {
                ask(&n, (*ip).into(), proto::PORT, None);
            }
        });
    }
}
