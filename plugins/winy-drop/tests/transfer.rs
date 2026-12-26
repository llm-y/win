//! Two of our own nodes on this machine, over real encrypted connections.
use std::fs;
use std::net::{IpAddr, Ipv4Addr};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, channel};
use std::time::Duration;
use winy_drop_net::{Config, Device, Event, Kind, Node, Offer, SendError};

const HERE: IpAddr = IpAddr::V4(Ipv4Addr::LOCALHOST);

struct Side {
    node: Node,
    events: Receiver<Event>,
    dir: PathBuf,
}

impl Side {
    fn new(name: &str) -> Side {
        let dir = std::env::temp_dir().join(format!("winy-drop-t-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let (tx, events) = channel();
        let node = Node::start(Config { alias: name.into(), dir: dir.clone(), port: 0, discover: false }, move |e| { let _ = tx.send(e); }).unwrap();
        Side { node, events, dir }
    }
    /// The next event that is not about progress or the list.
    fn next(&self) -> Event {
        loop {
            match self.events.recv_timeout(Duration::from_secs(20)).expect("nothing happened") {
                Event::Devices | Event::Receiving { .. } | Event::Sending { .. } => {}
                e => return e,
            }
        }
    }
    fn offer(&self) -> Offer {
        match self.next() { Event::Offer(o) => o, e => panic!("{e:?}") }
    }
    fn sees(&self, other: &Side) -> Device {
        assert!(self.node.look_at(HERE, other.node.port()));
        self.node.devices().into_iter().find(|d| d.fingerprint == other.node.fingerprint()).unwrap()
    }
    fn sent(&self) -> Result<usize, SendError> {
        match self.next() { Event::Sent(r) => r, e => panic!("{e:?}") }
    }
}
impl Drop for Side {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.dir);
    }
}

fn write(p: &Path, len: usize) -> Vec<u8> {
    fs::create_dir_all(p.parent().unwrap()).unwrap();
    let b: Vec<u8> = (0..len).map(|i| (i * 31 % 251) as u8).collect();
    fs::write(p, &b).unwrap();
    b
}

#[test]
fn files_and_folders_arrive_as_they_were() {
    let (a, b) = (Side::new("a1"), Side::new("b1"));
    let one = write(&a.dir.join("out/foto é.jpg"), 3_000_001);
    let two = write(&a.dir.join("out/album/deep/two.bin"), 10);
    write(&a.dir.join("out/album/empty.txt"), 0);
    let to = a.sees(&b);
    assert_eq!((to.alias.as_str(), to.kind), ("b1", Kind::Computer));
    a.node.send(&to, vec![a.dir.join("out/foto é.jpg"), a.dir.join("out/album")]).unwrap();
    let o = b.offer();
    assert_eq!((o.from.as_str(), o.files.len(), o.bytes), ("a1", 3, 3_000_011));
    assert!(fs::read_dir(&b.dir).unwrap().next().is_none(), "nothing is written before the answer");
    b.node.answer(&o.id, true);
    assert_eq!(a.sent(), Ok(3));
    match b.next() {
        Event::Received { files, missing: 0, stopped: false } => assert_eq!(files.len(), 3),
        e => panic!("{e:?}"),
    }
    assert_eq!(fs::read(b.dir.join("foto é.jpg")).unwrap(), one);
    assert_eq!(fs::read(b.dir.join("album/deep/two.bin")).unwrap(), two);
    assert_eq!(fs::metadata(b.dir.join("album/empty.txt")).unwrap().len(), 0);
}

#[test]
fn no_means_no_and_too_many_offers_are_not_shown() {
    let (a, b) = (Side::new("a2"), Side::new("b2"));
    write(&a.dir.join("x"), 5);
    let to = a.sees(&b);
    for _ in 0..3 {
        a.node.send(&to, vec![a.dir.join("x")]).unwrap();
        let o = b.offer();
        b.node.answer(&o.id, false);
        assert_eq!(a.sent(), Err(SendError::Declined));
    }
    a.node.send(&to, vec![a.dir.join("x")]).unwrap();
    assert_eq!(a.sent(), Err(SendError::Declined));
    assert!(b.events.try_recv().is_err(), "the fourth was shown");
    assert!(fs::read_dir(&b.dir).unwrap().next().is_none());
}

#[test]
fn the_sender_takes_it_back() {
    let (a, b) = (Side::new("a3"), Side::new("b3"));
    write(&a.dir.join("x"), 5);
    a.node.send(&a.sees(&b), vec![a.dir.join("x")]).unwrap();
    let o = b.offer();
    a.node.stop_sending();
    assert_eq!(a.sent(), Err(SendError::Stopped));
    assert!(matches!(b.next(), Event::OfferGone));
    b.node.answer(&o.id, true); // too late
    assert!(b.events.recv_timeout(Duration::from_millis(600)).is_err());
}

#[test]
fn either_side_stops_in_the_middle() {
    for receiver in [true, false] {
        let (a, b) = (Side::new(&format!("a4{receiver}")), Side::new(&format!("b4{receiver}")));
        fs::File::create(a.dir.join("big")).unwrap().set_len(300 << 20).unwrap();
        a.node.send(&a.sees(&b), vec![a.dir.join("big")]).unwrap();
        let o = b.offer();
        b.node.answer(&o.id, true);
        while !matches!(b.events.recv_timeout(Duration::from_secs(20)).unwrap(), Event::Receiving { .. }) {}
        if receiver { b.node.stop_receiving() } else { a.node.stop_sending() }
        assert!(matches!(a.sent(), Err(SendError::Stopped | SendError::Failed)));
        match b.next() {
            Event::Received { files, missing: 1, .. } => assert!(files.is_empty()),
            e => panic!("{e:?}"),
        }
        assert!(fs::read_dir(&b.dir).unwrap().next().is_none(), "a piece was left behind");
    }
}

#[test]
fn a_device_that_is_not_the_one_expected_gets_nothing() {
    let (a, b, c) = (Side::new("a5"), Side::new("b5"), Side::new("c5"));
    write(&a.dir.join("x"), 5);
    let wrong = Device { port: c.node.port(), ..a.sees(&b) }; // b's name and fingerprint at c's address
    a.node.send(&wrong, vec![a.dir.join("x")]).unwrap();
    assert_eq!(a.sent(), Err(SendError::Unreachable));
    assert!(c.events.recv_timeout(Duration::from_millis(300)).is_err());
}

#[test]
fn one_sender_at_a_time() {
    let (a, b, c) = (Side::new("a6"), Side::new("b6"), Side::new("c6"));
    write(&a.dir.join("x"), 5);
    write(&c.dir.join("y"), 5);
    a.node.send(&a.sees(&b), vec![a.dir.join("x")]).unwrap();
    let o = b.offer();
    let to = c.sees(&b);
    c.node.send(&to, vec![c.dir.join("y")]).unwrap();
    assert_eq!(c.node.send(&to, vec![c.dir.join("y")]), Err(SendError::Already));
    assert_eq!(c.sent(), Err(SendError::Busy));
    b.node.answer(&o.id, true);
    assert_eq!(a.sent(), Ok(1));
}
