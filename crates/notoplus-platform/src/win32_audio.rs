use crate::notifications::ToastAudioMode;
use std::f32::consts::TAU;
use std::sync::OnceLock;
use windows::Win32::Media::Audio::{PlaySoundW, SND_ASYNC, SND_MEMORY, SND_NODEFAULT};
use windows::core::PCWSTR;

const SAMPLE_RATE: u32 = 22_050;

fn synthesize_chime_wav_u16(tones: &[(f32, f32, f32)]) -> Vec<u16> {
    let mut samples: Vec<i16> = Vec::new();
    for &(freq_hz, duration_sec, gain) in tones {
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            clippy::cast_precision_loss,
            reason = "Short positive chime duration in milliseconds fits well inside usize"
        )]
        let count = ((SAMPLE_RATE as f32) * duration_sec).max(1.0) as usize;
        #[expect(
            clippy::cast_precision_loss,
            reason = "Small sample count (< 10_000) converts exactly to f32"
        )]
        let inv_count = 1.0_f32 / (count as f32);
        #[expect(
            clippy::cast_precision_loss,
            reason = "Sample rate 22050 fits accurately in f32"
        )]
        let inv_rate = 1.0_f32 / (SAMPLE_RATE as f32);

        for idx in 0..count {
            #[expect(
                clippy::cast_precision_loss,
                reason = "Sample index < 10_000 fits accurately in f32"
            )]
            let t = (idx as f32) * inv_rate;
            #[expect(
                clippy::cast_precision_loss,
                reason = "Sample index < 10_000 fits accurately in f32"
            )]
            let progress = (idx as f32) * inv_count;
            let attack = (progress * 18.0).min(1.0);
            let decay = (1.0 - progress).powf(1.8);
            let wave = (TAU * freq_hz * t).sin();
            let scaled = (wave * attack * decay * gain * f32::from(i16::MAX))
                .clamp(f32::from(i16::MIN), f32::from(i16::MAX));
            #[expect(
                clippy::cast_possible_truncation,
                reason = "Clamped explicitly to i16::MIN..=i16::MAX"
            )]
            samples.push(scaled as i16);
        }
    }

    let data_bytes = u32::try_from(samples.len().saturating_mul(2)).unwrap_or(0);
    let riff_size = 36_u32.saturating_add(data_bytes);
    let byte_rate = SAMPLE_RATE.saturating_mul(2);
    let mut wav = Vec::with_capacity(44 + samples.len().saturating_mul(2));
    wav.extend_from_slice(b"RIFF");
    wav.extend_from_slice(&riff_size.to_le_bytes());
    wav.extend_from_slice(b"WAVE");
    wav.extend_from_slice(b"fmt ");
    wav.extend_from_slice(&16_u32.to_le_bytes());
    wav.extend_from_slice(&1_u16.to_le_bytes());
    wav.extend_from_slice(&1_u16.to_le_bytes());
    wav.extend_from_slice(&SAMPLE_RATE.to_le_bytes());
    wav.extend_from_slice(&byte_rate.to_le_bytes());
    wav.extend_from_slice(&2_u16.to_le_bytes());
    wav.extend_from_slice(&16_u16.to_le_bytes());
    wav.extend_from_slice(b"data");
    wav.extend_from_slice(&data_bytes.to_le_bytes());
    for s in samples {
        wav.extend_from_slice(&s.to_le_bytes());
    }
    wav.as_chunks::<2>()
        .0
        .iter()
        .map(|&pair| u16::from_ne_bytes(pair))
        .collect()
}

fn static_wav_for_mode(mode: ToastAudioMode) -> Option<&'static [u16]> {
    static CHIME_WAV: OnceLock<Vec<u16>> = OnceLock::new();
    static POP_WAV: OnceLock<Vec<u16>> = OnceLock::new();
    static SUBTLE_WAV: OnceLock<Vec<u16>> = OnceLock::new();

    match mode {
        ToastAudioMode::Silent => None,
        ToastAudioMode::Chime => Some(
            CHIME_WAV
                .get_or_init(|| {
                    synthesize_chime_wav_u16(&[(880.0, 0.085, 0.24), (1318.5, 0.14, 0.22)])
                })
                .as_slice(),
        ),
        ToastAudioMode::Pop => Some(
            POP_WAV
                .get_or_init(|| {
                    synthesize_chime_wav_u16(&[(740.0, 0.055, 0.22), (1046.5, 0.09, 0.18)])
                })
                .as_slice(),
        ),
        ToastAudioMode::Subtle => Some(
            SUBTLE_WAV
                .get_or_init(|| synthesize_chime_wav_u16(&[(659.25, 0.09, 0.14)]))
                .as_slice(),
        ),
    }
}

pub(crate) fn play_completion_chime(mode: ToastAudioMode) {
    let Some(wav) = static_wav_for_mode(mode) else {
        return;
    };
    let flags = SND_MEMORY | SND_ASYNC | SND_NODEFAULT;
    // SAFETY: `wav` lives in a `'static OnceLock<Vec<u16>>` (naturally 2-byte aligned), so the
    // pointer stays valid for the entire duration of asynchronous `SND_MEMORY | SND_ASYNC` playback.
    let _ = unsafe { PlaySoundW(PCWSTR(wav.as_ptr()), None, flags) };
}
