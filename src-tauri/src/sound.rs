use std::f64::consts::PI;
use std::sync::OnceLock;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SoundKind {
    Chime,   // Stand reminder (warm ascending C5 -> G5 soft bell)
    Start,   // Standing started (short gentle single tone E5)
    Confirm, // Goal reached / seated confirmation (warm G5 -> C6)
}

const SAMPLE_RATE: u32 = 44_100;
/// Baked calm loudness scale so macOS (`afplay` at 1.0) and Windows (`PlaySoundW` at 1.0)
/// produce identical, gentle perceived loudness without startling the user.
const MASTER_GAIN: f64 = 0.65;

/// Synthesize a calm mono 16-bit PCM WAV buffer from `(freq_hz, start_sec, dur_sec, amp)` notes.
/// Uses a raised-cosine attack & release with a warm soft-bell / marimba harmonic envelope
/// (faster-decaying upper partials) for zero-click playback across macOS and Windows.
pub fn build_wav_bytes(notes: &[(f64, f64, f64, f64)]) -> Vec<u8> {
    let total_secs = notes
        .iter()
        .map(|(_, start, dur, _)| start + dur)
        .fold(0.0f64, f64::max)
        + 0.04;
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
            let attack_secs = 0.010_f64.min(dur * 0.25);
            let release_secs = 0.035_f64.min(dur * 0.40);
            let attack = if rel < attack_secs && attack_secs > 0.0 {
                0.5 * (1.0 - (PI * (rel / attack_secs)).cos())
            } else {
                1.0
            };
            let tail_fade = if rel > dur - release_secs && release_secs > 0.0 {
                let u = ((rel - (dur - release_secs)) / release_secs).clamp(0.0, 1.0);
                0.5 * (1.0 + (PI * u).cos())
            } else {
                1.0
            };
            let norm = rel / dur;
            let decay_1 = (-4.6 * norm).exp();
            let decay_2 = (-7.8 * norm).exp();
            let decay_3 = (-11.5 * norm).exp();
            let phase = 2.0 * PI * freq * rel;
            let tone = 0.78 * decay_1 * phase.sin()
                + 0.17 * decay_2 * (phase * 2.0).sin()
                + 0.05 * decay_3 * (phase * 3.0).sin();
            mix += amp * MASTER_GAIN * attack * tail_fade * tone;
        }
        let clamped = mix.clamp(-1.0, 1.0);
        let sample = (clamped * i16::MAX as f64).round() as i16;
        out.extend_from_slice(&sample.to_le_bytes());
    }

    out
}

fn wav_chime() -> &'static Vec<u8> {
    static WAV: OnceLock<Vec<u8>> = OnceLock::new();
    WAV.get_or_init(|| build_wav_bytes(&[(523.25, 0.0, 0.34, 0.28), (783.99, 0.12, 0.44, 0.25)]))
}

fn wav_start() -> &'static Vec<u8> {
    static WAV: OnceLock<Vec<u8>> = OnceLock::new();
    WAV.get_or_init(|| build_wav_bytes(&[(659.25, 0.0, 0.18, 0.22)]))
}

fn wav_confirm() -> &'static Vec<u8> {
    static WAV: OnceLock<Vec<u8>> = OnceLock::new();
    WAV.get_or_init(|| build_wav_bytes(&[(783.99, 0.0, 0.24, 0.22), (1046.50, 0.10, 0.38, 0.24)]))
}

fn wav_beep() -> &'static Vec<u8> {
    static WAV: OnceLock<Vec<u8>> = OnceLock::new();
    WAV.get_or_init(|| build_wav_bytes(&[(392.0, 0.0, 0.11, 0.15)]))
}

#[cfg(target_os = "macos")]
fn play_cached_wav(name: &str, bytes: &'static Vec<u8>) {
    let file_name = format!("{name}-v3.wav");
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
            .arg(&path)
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status();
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

    fn pcm_samples(wav: &[u8]) -> Vec<i16> {
        wav[44..]
            .chunks_exact(2)
            .map(|c| i16::from_le_bytes([c[0], c[1]]))
            .collect()
    }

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

    #[test]
    fn sound_envelopes_have_zero_click_edges_and_calm_normalized_peak() {
        for wav in [wav_chime(), wav_start(), wav_confirm(), wav_beep()] {
            let samples = pcm_samples(wav);
            assert!(samples.len() > 1000);
            assert!(samples[0].abs() <= 5, "first sample should start at zero");
            assert!(
                samples[samples.len() - 1].abs() <= 5,
                "last sample should end silently"
            );
            let peak = samples
                .iter()
                .map(|s| s.unsigned_abs())
                .max()
                .unwrap_or(0) as f64
                / f64::from(i16::MAX);
            assert!(
                peak > 0.04 && peak < 0.40,
                "expected calm normalized peak in (0.04, 0.40), got {peak:.4}"
            );
        }
    }
}
