//! 🧪 Generated test tone WAV contract: valid PCM16 header and three audible frequencies.
#![allow(clippy::unwrap_used, clippy::expect_used)]
macro_rules! t { ($name:ident, $body:block) => { #[test] fn $name() $body }; }
use radioflow::cubes::pump::cube_tone::tone_wav;
fn pcm() -> Vec<i16> {
    let wav = tone_wav();
    let (chunks, _) = wav[44..].as_chunks::<2>();
    chunks.iter().map(|c| i16::from_le_bytes(*c)).collect()
}
fn magnitude(samples: &[i16], hz: f32) -> f32 {
    let rate = 44_100.0f32;
    let (mut re, mut im) = (0.0f32, 0.0f32);
    for (n, s) in samples.iter().enumerate() {
        let a = std::f32::consts::TAU * hz * (n as f32) / rate;
        re += f32::from(*s) * a.cos();
        im += f32::from(*s) * a.sin();
    }
    (re * re + im * im).sqrt() / samples.len() as f32
}
t!(wav_starts_with_riff, {
    assert_eq!(&tone_wav()[0..4], b"RIFF");
});
t!(wav_wave_marker, {
    assert_eq!(&tone_wav()[8..12], b"WAVE");
});
t!(wav_fmt_chunk, {
    assert_eq!(&tone_wav()[12..16], b"fmt ");
});
t!(wav_data_chunk, {
    let w = tone_wav();
    assert!(w.windows(4).any(|x| x == b"data"));
});
t!(wav_length_exact, {
    assert_eq!(tone_wav().len(), 44 + 44_100 * 2 * 2);
});
t!(wav_stereo_flag_mono, {
    assert_eq!(u16::from_le_bytes([tone_wav()[22], tone_wav()[23]]), 1);
});
t!(wav_sample_rate, {
    assert_eq!(u32::from_le_bytes([tone_wav()[24], tone_wav()[25], tone_wav()[26], tone_wav()[27]]), 44_100);
});
t!(wav_bits_per_sample, {
    assert_eq!(u16::from_le_bytes([tone_wav()[34], tone_wav()[35]]), 16);
});
t!(wav_samples_count, {
    assert_eq!(pcm().len(), 44_100 * 2);
});
t!(wav_no_silence, {
    assert!(pcm().iter().any(|s| s.abs() > 1000));
});
t!(wav_amplitude_bounded, {
    assert!(pcm().iter().all(|s| s.abs() < i16::MAX));
});
t!(tone_110_present, {
    let s = &pcm()[..8192];
    assert!(magnitude(s, 110.0) > 500.0);
});
t!(tone_1000_present, {
    let s = &pcm()[..8192];
    assert!(magnitude(s, 1000.0) > 300.0);
});
t!(tone_8000_present, {
    let s = &pcm()[..8192];
    assert!(magnitude(s, 8000.0) > 100.0);
});
t!(tone_1500_absent, {
    let s = &pcm()[..8192];
    assert!(magnitude(s, 1500.0) < 50.0);
});
t!(tone_3000_absent, {
    let s = &pcm()[..8192];
    assert!(magnitude(s, 3000.0) < 50.0);
});
t!(tone_6000_absent, {
    let s = &pcm()[..8192];
    assert!(magnitude(s, 6000.0) < 50.0);
});
t!(tone_deterministic, {
    assert_eq!(tone_wav(), tone_wav());
});
