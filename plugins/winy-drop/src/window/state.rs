//! What the window knows, and what the events of the network change in it.
use super::texts;
use crate::layout::{Hit, Panel, View, size};
use std::path::PathBuf;
use std::time::Instant;
use winy_drop_net::{Device, Event, Node, Offer, SendError};

pub(super) enum Mode {
    Idle,
    Asked(Offer, Instant),
    Receiving { from: String, done: u64, total: u64 },
    /// The other person has to say yes.
    Waiting(String),
    Sending { to: String, done: u64, total: u64 },
    Note { title: String, body: String, bad: bool, open: Option<PathBuf> },
}

pub(super) struct App {
    pub node: Option<Node>,
    pub alias: String,
    pub dir: PathBuf,
    pub files: Vec<PathBuf>,
    pub devices: Vec<Device>,
    pub mode: Mode,
    pub hover: Option<Hit>,
    pub first: usize,
    pub dpi: i32,
    pub fonts: [isize; 4],
}

impl App {
    pub fn view(&self, w: i32, h: i32) -> View {
        let panel = match &self.mode {
            Mode::Idle => Panel::None,
            Mode::Asked(..) => Panel::Ask,
            Mode::Receiving { .. } | Mode::Waiting(_) | Mode::Sending { .. } => Panel::Busy,
            Mode::Note { open, .. } => Panel::Note(open.is_some()),
        };
        let mut v = View { w, h, files: !self.files.is_empty(), devices: self.devices.len(), first: 0, panel };
        v.first = self.first.min(v.last_first());
        v
    }

    pub fn busy(&self) -> bool {
        matches!(self.mode, Mode::Receiving { .. } | Mode::Waiting(_) | Mode::Sending { .. })
    }

    fn note(&mut self, title: String, body: String, bad: bool) {
        self.mode = Mode::Note { title, body, bad, open: None };
    }

    pub fn add(&mut self, paths: impl IntoIterator<Item = PathBuf>) {
        for p in paths {
            if !self.files.contains(&p) {
                self.files.push(p);
            }
        }
    }

    /// The card's title, text and progress.
    pub fn card(&self) -> (String, String, Option<f32>) {
        let part = |done: u64, total: u64| if total == 0 { 0.0 } else { (done as f64 / total as f64).min(1.0) as f32 };
        match &self.mode {
            Mode::Idle => Default::default(),
            Mode::Asked(o, _) => {
                let mut names: Vec<&str> = o.files.iter().take(3).map(|f| f.0.as_str()).collect();
                if o.files.len() > 3 {
                    names.push("…");
                }
                (texts::wants_to_send(&o.from), format!("{} · {}\n{}", texts::files(o.files.len()), size(o.bytes), names.join(", ")), None)
            }
            Mode::Receiving { from, done, total } => (texts::receiving(from), format!("{} / {}", size(*done), size(*total)), Some(part(*done, *total))),
            Mode::Waiting(to) => (texts::waiting(to), texts::waiting_hint().into(), None),
            Mode::Sending { to, done, total } => (texts::sending(to), format!("{} / {}", size(*done), size(*total)), Some(part(*done, *total))),
            Mode::Note { title, body, .. } => (title.clone(), body.clone(), None),
        }
    }

    /// Answers the offer. A click in the first moment was meant for what stood there before.
    pub fn answer(&mut self, yes: bool) {
        let Mode::Asked(o, since) = &self.mode else { return };
        if yes && since.elapsed().as_millis() < 500 {
            return;
        }
        if let Some(n) = &self.node {
            n.answer(&o.id, yes);
        }
        self.mode = if yes { Mode::Receiving { from: o.from.clone(), done: 0, total: o.bytes } } else { Mode::Idle };
    }

    pub fn stop(&mut self) {
        if let Some(n) = &self.node {
            if matches!(self.mode, Mode::Receiving { .. }) { n.stop_receiving() } else { n.stop_sending() }
        }
    }

    pub fn send(&mut self, device: usize) {
        let (Some(n), Some(d)) = (&self.node, self.devices.get(device)) else { return };
        if self.busy() || matches!(self.mode, Mode::Asked(..)) || self.files.is_empty() {
            return;
        }
        let r = n.send(d, self.files.clone());
        let to = d.alias.clone();
        match r {
            Ok(()) => self.mode = Mode::Waiting(to),
            Err(e) => self.note(texts::not_sent().into(), texts::error(&e), true),
        }
    }

    /// True: somebody is asking, the window has to be seen.
    pub fn event(&mut self, e: Event) -> bool {
        match e {
            Event::Devices => self.devices = self.node.as_ref().map(Node::devices).unwrap_or_default(),
            Event::Offer(o) => {
                // one thing at a time: the card shows what is being sent
                if self.busy() {
                    if let Some(n) = &self.node {
                        n.answer(&o.id, false);
                    }
                    return false;
                }
                self.mode = Mode::Asked(o, Instant::now());
                return true;
            }
            Event::OfferGone => if matches!(self.mode, Mode::Asked(..)) { self.mode = Mode::Idle },
            Event::Receiving { done, .. } => if let Mode::Receiving { done: d, .. } = &mut self.mode { *d = done },
            Event::Received { files, missing, stopped } => {
                let n = files.len();
                let (title, bad) = match (n, missing) {
                    (_, 0) => (texts::received(n), false),
                    (0, _) => (texts::nothing_received().into(), !stopped),
                    _ => (texts::partly(n, missing), true),
                };
                let body = if n > 0 { self.dir.display().to_string() } else { String::new() };
                self.mode = Mode::Note { title, body, bad, open: (n > 0).then(|| self.dir.clone()) };
            }
            Event::Sending { done, total } => {
                let to = match &self.mode { Mode::Waiting(to) | Mode::Sending { to, .. } => to.clone(), _ => return false };
                self.mode = Mode::Sending { to, done, total };
            }
            Event::Sent(r) => {
                let to = match &self.mode { Mode::Waiting(to) | Mode::Sending { to, .. } => to.clone(), _ => String::new() };
                match r {
                    Ok(n) => {
                        self.files.clear();
                        self.note(texts::sent(n), to, false);
                    }
                    Err(SendError::Stopped) => self.mode = Mode::Idle,
                    Err(e) => self.note(texts::not_sent().into(), texts::error(&e), true),
                }
            }
        }
        false
    }
}
