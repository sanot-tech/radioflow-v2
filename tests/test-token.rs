//! 🧪 HMAC stream token signing tests.
#![allow(clippy::unwrap_used, clippy::expect_used)]
macro_rules! t { ($name:ident, $body:block) => { #[test] fn $name() $body }; }
use radioflow::cubes::gate::cube_token::TokenSigner;
fn signer() -> TokenSigner {
    TokenSigner::new("unit-test-secret")
}
t!(roundtrip_https, {
    let s = signer();
    let u = "https://example.com/stream.mp3";
    assert_eq!(s.verify(&s.sign(u)).as_deref(), Some(u));
});
t!(roundtrip_http, {
    let s = signer();
    let u = "http://example.com/radio";
    assert_eq!(s.verify(&s.sign(u)).as_deref(), Some(u));
});
t!(roundtrip_query_string, {
    let s = signer();
    let u = "https://example.com/s?token=1&x=2";
    assert_eq!(s.verify(&s.sign(u)).as_deref(), Some(u));
});
t!(roundtrip_unicode_path, {
    let s = signer();
    let u = "https://example.com/радио";
    assert_eq!(s.verify(&s.sign(u)).as_deref(), Some(u));
});
t!(roundtrip_port, {
    let s = signer();
    let u = "http://example.com:8080/live";
    assert_eq!(s.verify(&s.sign(u)).as_deref(), Some(u));
});
t!(token_has_dot, {
    assert!(signer().sign("https://example.com/a").contains('.'));
});
t!(token_no_raw_slashes, {
    assert!(!signer().sign("https://example.com/a/b").contains('/'));
});
t!(tamper_payload_rejected, {
    let s = signer();
    let token = s.sign("https://example.com/a");
    let mut parts: Vec<&str> = token.split('.').collect();
    parts[0] = "AAAA";
    assert!(s.verify(&parts.join(".")).is_none());
});
t!(tamper_sig_rejected, {
    let s = signer();
    let token = s.sign("https://example.com/a");
    let mut chars: Vec<char> = token.chars().collect();
    let last = chars.len() - 1;
    chars[last] = if chars[last] == 'a' { 'b' } else { 'a' };
    assert!(s.verify(&chars.into_iter().collect::<String>()).is_none());
});
t!(wrong_secret_rejected, {
    let a = TokenSigner::new("a");
    let b = TokenSigner::new("b");
    assert!(b.verify(&a.sign("https://example.com/a")).is_none());
});
t!(empty_token_rejected, {
    assert!(signer().verify("").is_none());
});
t!(no_dot_rejected, {
    assert!(signer().verify("abcdef").is_none());
});
t!(bad_hex_rejected, {
    assert!(signer().verify("a.badhex").is_none());
});
t!(bad_base64_rejected, {
    assert!(signer().verify("!!!.00").is_none());
});
t!(extra_dot_rejected, {
    let s = signer();
    let token = format!("{}.extra", s.sign("https://example.com/a"));
    assert!(s.verify(&token).is_none());
});
t!(same_input_same_token, {
    let s = signer();
    assert_eq!(s.sign("https://example.com/a"), s.sign("https://example.com/a"));
});
t!(different_input_diff_token, {
    let s = signer();
    assert_ne!(s.sign("https://example.com/a"), s.sign("https://example.com/b"));
});
t!(empty_secret_uses_dev_fallback, {
    let s = TokenSigner::new("");
    assert!(s.verify(&s.sign("https://example.com/a")).is_some());
});
t!(sign_empty_url_roundtrip, {
    let s = signer();
    assert_eq!(s.verify(&s.sign("")).as_deref(), Some(""));
});
t!(signer_clone_same, {
    let s = signer();
    let c = s.clone();
    assert_eq!(c.verify(&s.sign("https://example.com/a")).as_deref(), Some("https://example.com/a"));
});
t!(token_debug_present, {
    assert!(format!("{:?}", signer()).contains("TokenSigner"));
});
t!(long_url_roundtrip, {
    let s = signer();
    let u = format!("https://example.com/{}", "a".repeat(2000));
    assert_eq!(s.verify(&s.sign(&u)).as_deref(), Some(u.as_str()));
});
t!(url_with_fragment, {
    let s = signer();
    let u = "https://example.com/a#frag";
    assert_eq!(s.verify(&s.sign(u)).as_deref(), Some(u));
});
t!(url_with_spaces, {
    let s = signer();
    let u = "https://example.com/a b";
    assert_eq!(s.verify(&s.sign(u)).as_deref(), Some(u));
});
t!(url_with_newline, {
    let s = signer();
    let u = "https://example.com/a\nb";
    assert_eq!(s.verify(&s.sign(u)).as_deref(), Some(u));
});
t!(different_secret_same_url_diff_sig, {
    let a = TokenSigner::new("a").sign("https://example.com/a");
    let b = TokenSigner::new("b").sign("https://example.com/a");
    assert_ne!(a, b);
});
