//! Writes one received file: into a ".part" next to its final name first, so a file that has its name is always complete.
use crate::identity::hex;
use crate::names::{numbered, safe};
use sha2::{Digest, Sha256};
use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};

#[derive(Debug, PartialEq)]
pub enum Failed {
    Checksum,
    Other,
}

/// Holds the name while the content arrives. Whatever is unfinished is deleted again.
struct Place {
    file: Option<File>,
    part: PathBuf,
    path: PathBuf,
    done: bool,
}

impl Place {
    fn take(wanted: &Path) -> io::Result<Place> {
        fs::create_dir_all(wanted.parent().unwrap_or(Path::new("")))?;
        for n in 1..10_000 {
            let path = numbered(wanted, n);
            match OpenOptions::new().write(true).create_new(true).open(&path) {
                Ok(_) => {}
                Err(e) if e.kind() == io::ErrorKind::AlreadyExists || path.is_dir() => continue,
                Err(e) => return Err(e),
            }
            let mut part = path.clone().into_os_string();
            part.push(".part");
            let mut place = Place { file: None, part: part.into(), path, done: false };
            place.file = Some(OpenOptions::new().write(true).create_new(true).open(&place.part)?);
            return Ok(place);
        }
        Err(io::ErrorKind::AlreadyExists.into())
    }
}

impl Drop for Place {
    fn drop(&mut self) {
        let ours = self.file.take().is_some(); // closed before it is deleted
        if !self.done {
            if ours {
                let _ = fs::remove_file(&self.part);
            }
            let _ = fs::remove_file(&self.path);
        }
    }
}

/// `tick` gets the length of every piece and says whether to go on.
pub fn save(dir: &Path, name: &str, size: u64, sha256: Option<&str>, body: &mut impl Read, mut tick: impl FnMut(u64) -> bool) -> Result<PathBuf, Failed> {
    let other = |_: io::Error| Failed::Other;
    let mut place = Place::take(&dir.join(safe(name))).map_err(other)?;
    let (mut left, mut sum) = (size, sha256.map(|_| Sha256::new()));
    let mut buf = vec![0; 128 * 1024];
    let mut out = place.file.as_ref().ok_or(Failed::Other)?;
    loop {
        let n = body.read(&mut buf).map_err(other)?;
        if n == 0 {
            break;
        }
        // never more than was offered and accepted
        left = left.checked_sub(n as u64).ok_or(Failed::Other)?;
        out.write_all(&buf[..n]).map_err(other)?;
        if let Some(s) = &mut sum {
            s.update(&buf[..n]);
        }
        if !tick(n as u64) {
            return Err(Failed::Other);
        }
    }
    if left > 0 {
        return Err(Failed::Other);
    }
    if let (Some(s), Some(want)) = (sum, sha256) {
        if !hex(&s.finalize()).eq_ignore_ascii_case(want) {
            return Err(Failed::Checksum);
        }
    }
    place.file = None;
    if fs::rename(&place.part, &place.path).is_err() {
        let _ = fs::remove_file(&place.part);
        return Err(Failed::Other);
    }
    from_outside(&place.path);
    place.done = true;
    Ok(place.path.clone())
}

/// Marks the file as coming from another computer, as a browser does: SmartScreen then checks a program before it starts.
fn from_outside(path: &Path) {
    if cfg!(windows) {
        let mut mark = path.as_os_str().to_os_string();
        mark.push(":Zone.Identifier");
        let _ = fs::write(mark, "[ZoneTransfer]\r\nZoneId=3\r\n"); // FAT and exFAT have no place for it
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dir(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("winy-drop-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }
    fn names(d: &Path) -> Vec<String> {
        let mut v: Vec<_> = fs::read_dir(d).unwrap().map(|e| e.unwrap().file_name().to_string_lossy().into_owned()).collect();
        v.sort();
        v
    }

    #[test]
    fn a_file_already_there_is_never_replaced() {
        let d = dir("twice");
        fs::write(d.join("a.txt"), "mine").unwrap();
        assert_eq!(save(&d, "../a.txt", 3, None, &mut &b"new"[..], |_| true), Ok(d.join("a (2).txt")));
        assert_eq!(fs::read(d.join("a.txt")).unwrap(), b"mine");
        assert_eq!(fs::read(d.join("a (2).txt")).unwrap(), b"new");
        fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn what_is_not_complete_leaves_nothing_behind() {
        let d = dir("cut");
        let hash = hex(&Sha256::digest(b"abc"));
        assert_eq!(save(&d, "short", 4, None, &mut &b"abc"[..], |_| true), Err(Failed::Other));
        assert_eq!(save(&d, "long", 2, None, &mut &b"abc"[..], |_| true), Err(Failed::Other));
        assert_eq!(save(&d, "stopped", 3, None, &mut &b"abc"[..], |_| false), Err(Failed::Other));
        assert_eq!(save(&d, "wrong", 3, Some(&hash), &mut &b"abd"[..], |_| true), Err(Failed::Checksum));
        assert!(names(&d).is_empty(), "{:?}", names(&d));
        assert!(save(&d, "right", 3, Some(&hash.to_lowercase()), &mut &b"abc"[..], |_| true).is_ok());
        assert_eq!(names(&d), ["right"]);
        fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn a_part_of_someone_else_is_left_alone() {
        let d = dir("part");
        fs::write(d.join("a.part"), "theirs").unwrap();
        assert_eq!(save(&d, "a", 1, None, &mut &b"x"[..], |_| true), Err(Failed::Other));
        assert_eq!(names(&d), ["a.part"]);
        fs::remove_dir_all(d).unwrap();
    }
}
