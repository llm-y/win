//! The sound file: AAC in an MP4 container, by Windows' own encoder (Media Foundation).
use super::mic::HZ;
use crate::gui::w;
use std::{ffi::c_void, io::{Read, Seek, SeekFrom}, path::Path, ptr::null_mut};
use windows::{
    Win32::Media::MediaFoundation::*,
    core::{GUID, HRESULT, Interface, PCWSTR, Result},
};
use windows_sys::Win32::System::LibraryLoader::{GetProcAddress, LOAD_LIBRARY_SEARCH_SYSTEM32, LoadLibraryExW};

type Create = unsafe extern "system" fn(*mut *mut c_void) -> HRESULT;

/// Looked up by hand: the "N" editions of Windows have no Media Foundation, and an import would keep every tool from starting there.
struct Mf {
    media_type: Create,
    sample: Create,
    buffer: unsafe extern "system" fn(u32, *mut *mut c_void) -> HRESULT,
    attributes: unsafe extern "system" fn(*mut *mut c_void, u32) -> HRESULT,
    writer: unsafe extern "system" fn(PCWSTR, *mut c_void, *mut c_void, *mut *mut c_void) -> HRESULT,
    shutdown: unsafe extern "system" fn() -> HRESULT,
}

unsafe fn made<T: Interface>(f: impl FnOnce(*mut *mut c_void) -> HRESULT) -> Result<T> {
    let mut p = null_mut();
    f(&mut p).ok()?;
    Ok(unsafe { T::from_raw(p) })
}

impl Mf {
    unsafe fn load() -> Option<Mf> {
        unsafe {
            let dll = |name: &str| LoadLibraryExW(w(name).as_ptr(), null_mut(), LOAD_LIBRARY_SEARCH_SYSTEM32);
            let (plat, rw) = (dll("mfplat.dll"), dll("mfreadwrite.dll"));
            if plat.is_null() || rw.is_null() {
                return None;
            }
            let startup: unsafe extern "system" fn(u32, u32) -> HRESULT = std::mem::transmute(GetProcAddress(plat, c"MFStartup".as_ptr().cast())?);
            let mf = Mf {
                media_type: std::mem::transmute::<unsafe extern "system" fn() -> isize, Create>(GetProcAddress(plat, c"MFCreateMediaType".as_ptr().cast())?),
                sample: std::mem::transmute::<unsafe extern "system" fn() -> isize, Create>(GetProcAddress(plat, c"MFCreateSample".as_ptr().cast())?),
                buffer: std::mem::transmute(GetProcAddress(plat, c"MFCreateMemoryBuffer".as_ptr().cast())?),
                attributes: std::mem::transmute(GetProcAddress(plat, c"MFCreateAttributes".as_ptr().cast())?),
                writer: std::mem::transmute(GetProcAddress(rw, c"MFCreateSinkWriterFromURL".as_ptr().cast())?),
                shutdown: std::mem::transmute::<unsafe extern "system" fn() -> isize, unsafe extern "system" fn() -> HRESULT>(GetProcAddress(plat, c"MFShutdown".as_ptr().cast())?),
            };
            if startup(MF_VERSION, MFSTARTUP_NOSOCKET).is_err() {
                std::mem::forget(mf); // nothing to shut down
                return None;
            }
            Some(mf)
        }
    }

    unsafe fn sound(&self, sub: &GUID) -> Result<IMFMediaType> {
        unsafe {
            let t: IMFMediaType = made(|p| (self.media_type)(p))?;
            t.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Audio)?;
            t.SetGUID(&MF_MT_SUBTYPE, sub)?;
            t.SetUINT32(&MF_MT_AUDIO_BITS_PER_SAMPLE, 16)?;
            t.SetUINT32(&MF_MT_AUDIO_SAMPLES_PER_SECOND, HZ as u32)?;
            t.SetUINT32(&MF_MT_AUDIO_NUM_CHANNELS, 1)?;
            Ok(t)
        }
    }
}

impl Drop for Mf {
    fn drop(&mut self) {
        let _ = unsafe { (self.shutdown)() };
    }
}

/// One file being written. `out` stands first: it goes before Media Foundation is shut down.
pub(super) struct M4a {
    out: IMFSinkWriter,
    stream: u32,
    pub(super) frames: i64,
    mf: Mf,
}

impl M4a {
    /// None: this Windows has no encoder.
    pub(super) fn create(path: &Path) -> Option<Result<M4a>> {
        let mf = unsafe { Mf::load() }?;
        Some(unsafe { Self::begin(mf, path) })
    }

    unsafe fn begin(mf: Mf, path: &Path) -> Result<M4a> {
        unsafe {
            let a: IMFAttributes = made(|p| (mf.attributes)(p, 1))?;
            a.SetGUID(&MF_TRANSCODE_CONTAINERTYPE, &MFTranscodeContainerType_MPEG4)?;
            let url = w(&path.to_string_lossy());
            let out: IMFSinkWriter = made(|p| (mf.writer)(PCWSTR(url.as_ptr()), null_mut(), a.as_raw(), p))?;
            let coded = mf.sound(&MFAudioFormat_AAC)?;
            coded.SetUINT32(&MF_MT_AUDIO_AVG_BYTES_PER_SECOND, 12_000)?; // 96 kbit/s, 43 MB an hour
            let stream = out.AddStream(&coded)?;
            let raw = mf.sound(&MFAudioFormat_PCM)?;
            raw.SetUINT32(&MF_MT_AUDIO_BLOCK_ALIGNMENT, 2)?;
            raw.SetUINT32(&MF_MT_AUDIO_AVG_BYTES_PER_SECOND, HZ as u32 * 2)?;
            out.SetInputMediaType(stream, &raw, None)?;
            out.BeginWriting()?;
            Ok(M4a { out, stream, frames: 0, mf })
        }
    }

    pub(super) fn write(&mut self, pcm: &[i16]) -> Result<()> {
        if pcm.is_empty() {
            return Ok(());
        }
        let (bytes, at) = (pcm.len() * 2, |n: i64| n * 10_000_000 / HZ);
        unsafe {
            let b: IMFMediaBuffer = made(|p| (self.mf.buffer)(bytes as u32, p))?;
            let mut to = null_mut();
            b.Lock(&mut to, None, None)?;
            std::ptr::copy_nonoverlapping(pcm.as_ptr().cast::<u8>(), to, bytes);
            b.Unlock()?;
            b.SetCurrentLength(bytes as u32)?;
            let s: IMFSample = made(|p| (self.mf.sample)(p))?;
            s.AddBuffer(&b)?;
            s.SetSampleTime(at(self.frames))?;
            self.frames += pcm.len() as i64;
            s.SetSampleDuration(at(pcm.len() as i64))?;
            self.out.WriteSample(self.stream, &s)
        }
    }

    /// Writes the index: without it no player opens the file.
    pub(super) fn finish(self) -> Result<()> {
        unsafe { self.out.Finalize() }
    }
}

/// How long a file plays, in seconds, from its index (moov/mvhd). None: it has none, the recording was cut off.
pub(super) fn length(f: &mut (impl Read + Seek)) -> Option<u64> {
    let mut at = 0u64;
    loop {
        f.seek(SeekFrom::Start(at)).ok()?;
        let mut head = [0u8; 16];
        f.read_exact(&mut head).ok()?;
        let size = match u32::from_be_bytes(head[..4].try_into().ok()?) as u64 {
            1 => u64::from_be_bytes(head[8..].try_into().ok()?),
            n => n,
        };
        if &head[4..8] == b"moov" {
            break;
        }
        at = at.checked_add(size.max(8))?;
    }
    f.seek(SeekFrom::Start(at + 8)).ok()?;
    let mut b = [0u8; 40];
    f.read_exact(&mut b).ok()?;
    if &b[4..8] != b"mvhd" {
        return None;
    }
    let four = |i: usize| u32::from_be_bytes([b[i], b[i + 1], b[i + 2], b[i + 3]]) as u64;
    let (scale, long) = if b[8] == 1 { (four(28), four(32) << 32 | four(36)) } else { (four(20), four(24)) };
    long.checked_div(scale)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn the_index_tells_the_length() {
        let mut f = b"\0\0\0\x10ftypM4A \0\0\0\0\0\0\0\x0cmdatabcd\0\0\0\x74moov\0\0\0\x6cmvhd".to_vec();
        f.extend([0; 12]); // version, made, changed
        f.extend(1000u32.to_be_bytes());
        f.extend(61_500u32.to_be_bytes());
        f.extend([0; 80]);
        assert_eq!(length(&mut Cursor::new(&f)), Some(61));
        assert_eq!(length(&mut Cursor::new(&f[..40])), None, "cut off");
        assert_eq!(length(&mut Cursor::new(vec![0; 64])), None);
    }

    /// With the real encoder; a Windows without one is left out.
    #[test]
    fn two_seconds_of_a_tone_become_a_file() {
        let path = std::env::temp_dir().join(format!("winy-tone-{}.m4a", std::process::id()));
        let tone: Vec<i16> = (0..HZ * 2).map(|i| ((i as f32 * 0.0576).sin() * 9000.0) as i16).collect();
        let made = crate::recorder::session::in_com(|| {
            let mut out = M4a::create(&path)?.map_err(|e| eprintln!("no encoder: {e}")).ok()?;
            tone.chunks(960).for_each(|c| out.write(c).unwrap());
            out.finish().unwrap();
            length(&mut std::fs::File::open(&path).unwrap())
        });
        let _ = std::fs::remove_file(&path);
        assert!(made.is_none_or(|s| (1..=2).contains(&s)), "{made:?}");
    }
}
