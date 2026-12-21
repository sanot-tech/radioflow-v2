//! 🧊 CUBE: tone
//! 📅 DATE: 2026-12-21
//! 🎯 PURPOSE: generate a small multi-tone WAV so real audio/FFT/EQ tests run without external streams.
//! 🔲 FACES: input → GET /test/tone.wav | output → audio/wav | errors → none
//! 🧬 KIND: Pump | REPLACE: fixed test signal; any path serving WAV works
//! 🧩 NEIGHBORS: station fixture, UI audio tests | ⚡ PATH: pure buffer generation, cached by browser
use axum::http::{StatusCode, header};
use axum::response::{IntoResponse, Response};

const RATE: u32 = 44_100;
const SECONDS: u32 = 2;
const AMPS: [(f32, f32); 3] = [(110.0, 0.28), (1000.0, 0.22), (8000.0, 0.12)];

/// Build a PCM16 mono WAV with three tones (bass, mid, high) for real DSP checks.
#[must_use]
pub fn tone_wav() -> Vec<u8> {
    let samples = RATE * SECONDS;
    let data_len = samples * 2;
    let mut out = Vec::with_capacity(44 + data_len as usize);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&(36 + data_len).to_le_bytes());
    out.extend_from_slice(b"WAVEfmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&RATE.to_le_bytes());
    out.extend_from_slice(&(RATE * 2).to_le_bytes());
    out.extend_from_slice(&2u16.to_le_bytes());
    out.extend_from_slice(&16u16.to_le_bytes());
    out.extend_from_slice(b"data");
    out.extend_from_slice(&data_len.to_le_bytes());
    for n in 0..samples {
        let t = n as f32 / RATE as f32;
        let mut sample = 0.0f32;
        for (hz, amp) in AMPS {
            sample += (std::f32::consts::TAU * hz * t).sin() * amp;
        }
        let pcm = (sample.clamp(-0.98, 0.98) * f32::from(i16::MAX)) as i16;
        out.extend_from_slice(&pcm.to_le_bytes());
    }
    out
}

pub async fn handle() -> Response {
    (StatusCode::OK, [(header::CONTENT_TYPE, "audio/wav"), (header::CACHE_CONTROL, "public, max-age=3600")], tone_wav()).into_response()
}
