//! The network part without the window, to try it against LocalSend on any system.
//!   cargo run -p winy-drop --example drop -- receive <folder> [port]      says yes to everything
//!   cargo run -p winy-drop --example drop -- send <ip> <port> <file>...
use std::{path::PathBuf, sync::mpsc, time::Duration};
use winy_drop_net::{Config, Event, Node, proto::PORT};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    let (tx, events) = mpsc::channel();
    let start = |dir: &str, port, discover| {
        let tx = tx.clone();
        Node::start(Config { alias: "Winy test".into(), dir: dir.into(), port, discover }, move |e| { let _ = tx.send(e); }).expect("start")
    };
    match words[..] {
        ["receive", dir, ref port @ ..] => {
            let n = start(dir, port.first().map_or(PORT, |p| p.parse().expect("port")), true);
            println!("port {} fingerprint {}", n.port(), n.fingerprint());
            for e in events {
                println!("{e:?}");
                if let Event::Offer(o) = &e { n.answer(&o.id, true) }
                if let Event::Devices = e { println!("{:?}", n.devices()) }
            }
        }
        ["send", ip, port, ref files @ ..] => {
            let n = start(".", 0, false);
            assert!(n.look_at(ip.parse().expect("ip"), port.parse().expect("port")), "nobody there");
            println!("{:?}", n.devices());
            n.send(&n.devices()[0], files.iter().map(PathBuf::from).collect()).expect("send");
            while let Ok(e) = events.recv_timeout(Duration::from_secs(60)) {
                println!("{e:?}");
                if let Event::Sent(r) = e { std::process::exit(i32::from(r.is_err())) }
            }
        }
        _ => eprintln!("receive <folder> [port] | send <ip> <port> <file>..."),
    }
}
