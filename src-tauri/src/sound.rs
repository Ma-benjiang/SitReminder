use std::f64::consts::PI;
use std::sync::OnceLock;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SoundKind {
    Chime,   // Stand reminder (warm ascending C5 -> G5 soft bell)
    Start,   // Standing started (short gentle single tone E5)
    Confirm, // Goal reached / seated confirmation (warm G5 -> C6)
}

const SAMPLE_RATE: u32 = 44_100;

/// Synthesize a calm mono 16-bit PCM WAV buffer from `(freq_hz, start_sec, dur_sec, amp)` notes.
pub fn build_wav_bytes(notes: &[(f64, f64, f64, f64)]) -> Vec<u8> {
    let total_secs = notes
        .iter()
        .map(|(_, start, dur, _)| start + dur)
        .fold(0.0f64, f64::max)
        + 0.03;
    let num_samples = (total_secs * f64::from(SAMPLE_RATE)).ceil().max(1.0) as usize;
    let data_bytes = (num_samples * 2) as u32;
    let riff_size = 36 + data_bytes;

    let mut out = Vec::with_capacity(44 + data_bytes as usize);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&riff_size.to_le_bytes());
    out.extend_from_slice(b"WAVE");
    out.extend_from_slice(b"fmt ");
    out.extend_from_slice(&16u32.to_le_bytes()); // PCM chunk size
    out.extend_from_slice(&1u16.to_le_bytes()); // PCM format
    out.extend_from_slice(&1u16.to_le_bytes()); // mono
    out.extend_from_slice(&SAMPLE_RATE.to_le_bytes());
    out.extend_from_slice(&(SAMPLE_RATE * 2).to_le_bytes()); // byte rate
    out.extend_from_slice(&2u16.to_le_bytes()); // block align
    out.extend_from_slice(&16u16.to_le_bytes()); // bits per sample
    out.extend_from_slice(b"data");
    out.extend_from_slice(&data_bytes.to_le_bytes());

    for i in 0..num_samples {
        let t = (i as f64) / f64::from(SAMPLE_RATE);
        let mut mix = 0.0f64;
        for &(freq, start, dur, amp) in notes {
            if t < start || t > start + dur || dur <= 0.0 {
                continue;
            }
            let rel = t - start;
            let attack = (rel / 0.008).min(1.0);
            let tail_fade = (1.0 - ((rel - (dur - 0.025)) / 0.025).clamp(0.0, 1.0)).max(0.0);
            let decay = (-5.2 * (rel / dur)).exp();
            let env = attack * tail_fade * decay;
            let tone =
                0.85 * (2.0 * PI * freq * rel).sin() + 0.15 * (2.0 * PI * (freq * 2.0) * rel).sin();
            mix += amp * env * tone;
        }
        let clamped = mix.clamp(-1.0, 1.0);
        let sample = (clamped * i16::MAX as f64).round() as i16;
        out.extend_from_slice(&sample.to_le_bytes());
    }

    out
}

fn wav_chime() -> &'static Vec<u8> {
    static WAV: OnceLock<Vec<u8>> = OnceLock::new();
    WAV.get_or_init(|| build_wav_bytes(&[(523.25, 0.0, 0.28, 0.26), (783.99, 0.11, 0.36, 0.24)]))
}

fn wav_start() -> &'static Vec<u8> {
    static WAV: OnceLock<Vec<u8>> = OnceLock::new();
    WAV.get_or_init(|| build_wav_bytes(&[(659.25, 0.0, 0.14, 0.20)]))
}

fn wav_confirm() -> &'static Vec<u8> {
    static WAV: OnceLock<Vec<u8>> = OnceLock::new();
    WAV.get_or_init(|| build_wav_bytes(&[(783.99, 0.0, 0.20, 0.20), (1046.50, 0.09, 0.32, 0.22)]))
}

fn wav_beep() -> &'static Vec<u8> {
    static WAV: OnceLock<Vec<u8>> = OnceLock::new();
    WAV.get_or_init(|| build_wav_bytes(&[(392.0, 0.0, 0.09, 0.14)]))
}

#[cfg(target_os = "macos")]
fn play_cached_wav(name: &str, bytes: &'static Vec<u8>) {
    let file_name = format!("{name}.wav");
    std::thread::spawn(move || {
        let dir = std::env::temp_dir().join("sitreminder-sfx");
        if std::fs::create_dir_all(&dir).is_err() {
            return;
        }
        let path = dir.join(file_name);
        let needs_write = std::fs::metadata(&path)
            .map(|m| m.len() as usize != bytes.len())
            .unwrap_or(true);
        if needs_write {
            let tmp = path.with_extension("wav.tmp");
            if std::fs::write(&tmp, bytes).is_ok() {
                let _ = std::fs::rename(&tmp, &path);
            }
        }
        let _ = std::process::Command::new("/usr/bin/afplay")
            .args(["-v", "0.65"])
            .arg(&path)
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn();
    });
}

#[cfg(target_os = "macos")]
pub fn play(kind: SoundKind) {
    match kind {
        SoundKind::Chime => play_cached_wav("chime", wav_chime()),
        SoundKind::Start => play_cached_wav("start", wav_start()),
        SoundKind::Confirm => play_cached_wav("confirm", wav_confirm()),
    }
}

#[cfg(target_os = "macos")]
pub fn beep() {
    play_cached_wav("beep", wav_beep());
}

#[cfg(target_os = "windows")]
fn play_memory_wav(bytes: &'static Vec<u8>) {
    use windows_sys::Win32::Media::Audio::{PlaySoundW, SND_ASYNC, SND_MEMORY, SND_NODEFAULT};
    unsafe {
        PlaySoundW(
            bytes.as_ptr().cast::<u16>(),
            std::ptr::null_mut(),
            SND_MEMORY | SND_ASYNC | SND_NODEFAULT,
        );
    }
}

#[cfg(target_os = "windows")]
pub fn play(kind: SoundKind) {
    match kind {
        SoundKind::Chime => play_memory_wav(wav_chime()),
        SoundKind::Start => play_memory_wav(wav_start()),
        SoundKind::Confirm => play_memory_wav(wav_confirm()),
    }
}

#[cfg(target_os = "windows")]
pub fn beep() {
    play_memory_wav(wav_beep());
}

#[cfg(not(any(target_os = "macos", target_os = "windows")))]
pub fn play(_kind: SoundKind) {}

#[cfg(not(any(target_os = "macos", target_os = "windows")))]
pub fn beep() {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sound_wav_synthesis_produces_valid_riff_headers() {
        for wav in [wav_chime(), wav_start(), wav_confirm(), wav_beep()] {
            assert!(wav.len() > 44);
            assert_eq!(&wav[0..4], b"RIFF");
            assert_eq!(&wav[8..12], b"WAVE");
            assert_eq!(&wav[12..16], b"fmt ");
            assert_eq!(&wav[36..40], b"data");
            let data_len = u32::from_le_bytes(wav[40..44].try_into().unwrap()) as usize;
            assert_eq!(44 + data_len, wav.len());
        }
    }
}
