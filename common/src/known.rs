//! "Seen before": lists of what was already told, a text file per list in %APPDATA%\Winy, and the switches that are a file there.
use std::path::PathBuf;

/// Indices of the ids not remembered yet, and what to remember afterwards. The first look (no file) only takes stock.
fn fresh(known: Option<&str>, ids: &[String]) -> (Vec<usize>, Option<String>) {
    let mut text = known.unwrap_or_default().to_string();
    let mut seen: std::collections::HashSet<String> = text.lines().map(Into::into).collect();
    let mut new = vec![];
    for (i, id) in ids.iter().enumerate() {
        if seen.insert(id.clone()) {
            text += id;
            text.push('\n');
            new.push(i);
        }
    }
    let write = known.is_none() || !new.is_empty();
    (if known.is_none() { vec![] } else { new }, write.then_some(text))
}

fn file(name: &str) -> Option<PathBuf> {
    Some(PathBuf::from(std::env::var_os("APPDATA")?).join("Winy").join(name))
}

/// Indices of the ids that this list did not hold. They are remembered at once.
pub fn first(list: &str, ids: &[String]) -> Vec<usize> {
    let Some(p) = file(list) else { return vec![] };
    let known = match std::fs::read_to_string(&p) {
        Ok(t) => Some(t),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
        Err(_) => return vec![],
    };
    let (new, write) = fresh(known.as_deref(), ids);
    if let Some(text) = write {
        let _ = p.parent().map(std::fs::create_dir_all);
        if std::fs::write(&p, text).is_err() {
            return vec![]; // else the same notice came with every change
        }
    }
    new
}

/// A switch that is on unless its file is there.
pub fn on(off_file: &str) -> bool {
    file(off_file).is_none_or(|p| !p.exists())
}

pub fn set_on(off_file: &str, on: bool) -> bool {
    let Some(p) = file(off_file) else { return false };
    let _ = p.parent().map(std::fs::create_dir_all);
    if on { std::fs::remove_file(p).is_ok() } else { std::fs::write(p, b"").is_ok() }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_first_look_takes_stock_and_later_ones_tell() {
        let s = |v: &[&str]| v.iter().map(|x| x.to_string()).collect::<Vec<_>>();
        let (new, text) = fresh(None, &s(&["a", "b"]));
        assert!(new.is_empty());
        assert_eq!(text.as_deref(), Some("a\nb\n"));
        assert_eq!(fresh(text.as_deref(), &s(&["b", "a"])), (vec![], None));
        assert_eq!(fresh(text.as_deref(), &s(&["a", "c", "c"])), (vec![1], Some("a\nb\nc\n".into())), "told once");
        assert_eq!(fresh(Some(""), &s(&["a"])).0, [0], "an empty file is not a missing one");
        assert_eq!(fresh(None, &[]), (vec![], Some(String::new())), "nothing yet is a stock too");
    }
}
