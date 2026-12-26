//! The microphone (WASAPI). It is opened when a recording starts and let go when it ends; nothing listens in between.
use windows::Win32::{
    Foundation::E_ACCESSDENIED,
    Media::Audio::{
        AUDCLNT_BUFFERFLAGS_SILENT, AUDCLNT_SHAREMODE_SHARED, AUDCLNT_STREAMFLAGS_AUTOCONVERTPCM, AUDCLNT_STREAMFLAGS_SRC_DEFAULT_QUALITY, IAudioCaptureClient, IAudioClient, IMMDeviceEnumerator,
        MMDeviceEnumerator, WAVEFORMATEX, eCapture, eConsole,
    },
    System::Com::{CLSCTX_ALL, CoCreateInstance},
};

/// Sound frames in a second, one channel of 16 bits: a voice needs no more.
pub(super) const HZ: i64 = 48_000;

#[derive(Debug, PartialEq)]
pub(super) enum Failure {
    NoMicrophone,
    /// Switched off in the privacy settings of Windows.
    Denied,
    Other(String),
}

pub(super) struct Mic {
    client: IAudioClient,
    capture: IAudioCaptureClient,
}

impl Mic {
    pub(super) fn open() -> Result<Mic, Failure> {
        let fail = |e: windows::core::Error| if e.code() == E_ACCESSDENIED { Failure::Denied } else { Failure::Other(e.message()) };
        unsafe {
            let devices: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL).map_err(fail)?;
            let device = devices.GetDefaultAudioEndpoint(eCapture, eConsole).map_err(|_| Failure::NoMicrophone)?;
            let client: IAudioClient = device.Activate(CLSCTX_ALL, None).map_err(fail)?;
            let format = WAVEFORMATEX { wFormatTag: 1, nChannels: 1, nSamplesPerSec: HZ as u32, nAvgBytesPerSec: HZ as u32 * 2, nBlockAlign: 2, wBitsPerSample: 16, cbSize: 0 };
            // Windows converts, whatever the microphone runs at; one second of room
            client.Initialize(AUDCLNT_SHAREMODE_SHARED, AUDCLNT_STREAMFLAGS_AUTOCONVERTPCM | AUDCLNT_STREAMFLAGS_SRC_DEFAULT_QUALITY, 10_000_000, 0, &format, None).map_err(fail)?;
            let capture = client.GetService().map_err(fail)?;
            client.Start().map_err(fail)?;
            Ok(Mic { client, capture })
        }
    }

    /// Appends what was heard since the last call. False when the microphone is gone (unplugged).
    pub(super) fn read(&self, out: &mut Vec<i16>) -> bool {
        unsafe {
            loop {
                let Ok(waiting) = self.capture.GetNextPacketSize() else { return false };
                if waiting == 0 {
                    return true;
                }
                let (mut data, mut frames, mut flags) = (std::ptr::null_mut(), 0u32, 0u32);
                if self.capture.GetBuffer(&mut data, &mut frames, &mut flags, None, None).is_err() {
                    return false;
                }
                if flags & AUDCLNT_BUFFERFLAGS_SILENT.0 as u32 != 0 || data.is_null() {
                    out.resize(out.len() + frames as usize, 0);
                } else {
                    out.extend(std::slice::from_raw_parts(data, frames as usize * 2).chunks_exact(2).map(|b| i16::from_le_bytes([b[0], b[1]])));
                }
                if self.capture.ReleaseBuffer(frames).is_err() {
                    return false;
                }
            }
        }
    }
}

impl Drop for Mic {
    fn drop(&mut self) {
        let _ = unsafe { self.client.Stop() };
    }
}
