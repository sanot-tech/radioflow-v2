//! 🧊 CUBE: token
//! 📅 DATE: 2026-12-21
//! 🎯 PURPOSE: sign/verify stream URLs with HMAC-SHA256 so relay is not an open proxy.
//! 🔲 FACES: input → url / token | output → opaque signed token | errors → None/invalid
//! 🧬 KIND: Gate | REPLACE: signer swap doesn't touch relay or catalogue
//! 🧩 NEIGHBORS: stations API, relay, station view | ⚡ PATH: sync, constant-time verify
use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use hmac::{Hmac, Mac};
use sha2::Sha256;

#[derive(Debug, Clone)]
pub struct TokenSigner {
    secret: Vec<u8>,
}

impl TokenSigner {
    #[must_use]
    pub fn new(secret: impl Into<Vec<u8>>) -> Self {
        let mut secret = secret.into();
        if secret.is_empty() {
            secret = b"radioflow-dev-secret-change-me".to_vec();
        }
        Self { secret }
    }
    #[must_use]
    pub fn sign(&self, url: &str) -> String {
        let payload = URL_SAFE_NO_PAD.encode(url.as_bytes());
        let Ok(mut mac) = <Hmac<Sha256> as Mac>::new_from_slice(&self.secret) else {
            return String::new();
        };
        mac.update(url.as_bytes());
        let sig = hex::encode(mac.finalize().into_bytes());
        format!("{payload}.{sig}")
    }
    #[must_use]
    pub fn verify(&self, token: &str) -> Option<String> {
        let (payload, sig) = token.split_once('.')?;
        let sig_bytes = hex::decode(sig).ok()?;
        let url_bytes = URL_SAFE_NO_PAD.decode(payload).ok()?;
        let url = String::from_utf8(url_bytes).ok()?;
        let mut mac = <Hmac<Sha256> as Mac>::new_from_slice(&self.secret).ok()?;
        mac.update(url.as_bytes());
        mac.verify_slice(&sig_bytes).ok()?;
        Some(url)
    }
}
