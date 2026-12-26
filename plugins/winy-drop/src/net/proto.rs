//! The messages of the LocalSend protocol v2 (https://github.com/localsend/protocol).
use serde_json::{Map, Value, json};
use std::net::Ipv4Addr;

pub const PORT: u16 = 53317;
pub const GROUP: Ipv4Addr = Ipv4Addr::new(224, 0, 0, 167);
pub const MOST_FILES: usize = 10_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Phone,
    Computer,
}

/// What a device says about itself.
#[derive(Clone, Debug, PartialEq)]
pub struct Info {
    pub alias: String,
    pub model: String,
    pub kind: Kind,
    pub fingerprint: String,
    pub port: u16,
    pub https: bool,
    /// It asks for an answer (multicast only).
    pub announce: bool,
}

/// One line, of a length that fits a window, without marks that change how the rest reads.
pub fn shown(s: &str) -> String {
    let s: String = s.chars().filter(|c| !c.is_control() && !matches!(*c, '\u{200B}'..='\u{200F}' | '\u{202A}'..='\u{202E}' | '\u{2060}'..='\u{2069}')).take(60).collect();
    s.trim().to_string()
}

impl Info {
    pub fn parse(v: &Value) -> Option<Info> {
        let text = |k: &str| v.get(k).and_then(Value::as_str).unwrap_or_default();
        let alias = shown(text("alias"));
        Some(Info {
            alias: if alias.is_empty() { "?".into() } else { alias },
            model: shown(text("deviceModel")),
            kind: if text("deviceType") == "mobile" { Kind::Phone } else { Kind::Computer },
            fingerprint: Some(text("fingerprint")).filter(|f| !f.is_empty() && f.len() <= 128)?.to_ascii_uppercase(),
            port: v.get("port").and_then(Value::as_u64).and_then(|p| u16::try_from(p).ok()).filter(|&p| p > 0).unwrap_or(PORT),
            https: text("protocol") != "http",
            announce: v.get("announce").or_else(|| v.get("announcement")).and_then(Value::as_bool).unwrap_or(false),
        })
    }
}

/// This PC, as it tells others.
pub fn me(alias: &str, fingerprint: &str, port: u16) -> Value {
    json!({ "alias": alias, "version": "2.1", "deviceModel": "Windows", "deviceType": "desktop", "fingerprint": fingerprint, "port": port, "protocol": "https", "download": false })
}

#[derive(Clone, Debug, PartialEq)]
pub struct Offered {
    pub id: String,
    pub name: String,
    pub size: u64,
    pub sha256: Option<String>,
}

/// The sender and its files.
pub fn parse_offer(body: &[u8]) -> Option<(Info, Vec<Offered>)> {
    let v: Value = serde_json::from_slice(body).ok()?;
    let info = Info::parse(v.get("info")?)?;
    let files = v.get("files")?.as_object()?;
    if files.is_empty() || files.len() > MOST_FILES {
        return None;
    }
    let mut out = Vec::with_capacity(files.len());
    for (id, f) in files {
        out.push(Offered {
            id: id.clone(),
            name: f.get("fileName")?.as_str()?.to_string(),
            size: f.get("size")?.as_u64()?,
            sha256: f.get("sha256").and_then(Value::as_str).filter(|s| !s.is_empty()).map(str::to_string),
        });
    }
    out.iter().try_fold(0u64, |a, f| a.checked_add(f.size))?;
    Some((info, out))
}

pub fn offer(me: Value, files: &[(String, u64)]) -> String {
    let list: Map<String, Value> = files.iter().enumerate().map(|(i, (name, size))| {
        let id = i.to_string();
        (id.clone(), json!({ "id": id, "fileName": name, "size": size, "fileType": mime(name) }))
    }).collect();
    json!({ "info": me, "files": list }).to_string()
}

/// The session and the token of every file the receiver wants.
pub fn parse_accepted(body: &[u8]) -> Option<(String, Vec<(usize, String)>)> {
    let v: Value = serde_json::from_slice(body).ok()?;
    let files = v.get("files")?.as_object()?;
    let mut list: Vec<(usize, String)> = files.iter().filter_map(|(id, t)| Some((id.parse().ok()?, t.as_str()?.to_string()))).collect();
    list.sort();
    Some((v.get("sessionId")?.as_str()?.to_string(), list))
}

/// Phones put pictures and videos in their gallery by this.
fn mime(name: &str) -> &'static str {
    match name.rsplit_once('.').map(|(_, e)| e.to_ascii_lowercase()).as_deref() {
        Some("jpg" | "jpeg") => "image/jpeg",
        Some("png") => "image/png",
        Some("gif") => "image/gif",
        Some("webp") => "image/webp",
        Some("heic") => "image/heic",
        Some("mp4" | "m4v") => "video/mp4",
        Some("mov") => "video/quicktime",
        Some("mkv") => "video/x-matroska",
        Some("mp3") => "audio/mpeg",
        Some("pdf") => "application/pdf",
        Some("txt") => "text/plain",
        Some("apk") => "application/vnd.android.package-archive",
        _ => "application/octet-stream",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_offer_is_read_back() {
        let me = me("PC", "ab12", 53317);
        let (info, mut files) = parse_offer(offer(me, &[("a.jpg".into(), 5), ("dir/b.txt".into(), 0)]).as_bytes()).unwrap();
        files.sort_by(|a, b| a.id.cmp(&b.id));
        assert_eq!((info.alias.as_str(), info.fingerprint.as_str(), info.kind, info.https), ("PC", "AB12", Kind::Computer, true));
        assert_eq!(files[1], Offered { id: "1".into(), name: "dir/b.txt".into(), size: 0, sha256: None });
    }

    #[test]
    fn nonsense_is_refused() {
        let file = |size: &str| format!(r#"{{"info":{{"alias":"x","fingerprint":"f"}},"files":{{"a":{{"fileName":"n","size":{size}}},"b":{{"fileName":"n","size":{size}}}}}}}"#);
        assert!(parse_offer(file("1").as_bytes()).is_some());
        for bad in ["-1", "1.5", "\"1\"", "18446744073709551615"] {
            assert!(parse_offer(file(bad).as_bytes()).is_none(), "{bad}");
        }
        for bad in ["", "{}", r#"{"info":{"alias":"x","fingerprint":"f"},"files":{}}"#, r#"{"info":{"alias":"x"},"files":{"a":{"fileName":"n","size":1}}}"#] {
            assert!(parse_offer(bad.as_bytes()).is_none(), "{bad}");
        }
    }

    #[test]
    fn a_name_in_the_window_is_one_short_line() {
        let i = Info::parse(&json!({ "alias": format!("a\nb\u{202E}{}", "x".repeat(200)), "fingerprint": "f", "port": 70000 })).unwrap();
        assert!(i.alias.starts_with("abx") && i.alias.chars().count() == 60);
        assert_eq!(i.port, PORT);
    }

    #[test]
    fn the_answer_to_an_offer() {
        assert_eq!(parse_accepted(br#"{"sessionId":"s","files":{"1":"t1","0":"t0","x":"no"}}"#), Some(("s".into(), vec![(0, "t0".into()), (1, "t1".into())])));
        assert_eq!(parse_accepted(b"[]"), None);
    }
}
