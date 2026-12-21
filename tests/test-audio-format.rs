//! 🧪 Audio content-type allowlist tests.
#![allow(clippy::unwrap_used, clippy::expect_used)]
macro_rules! t { ($name:ident, $body:block) => { #[test] fn $name() $body }; }
use radioflow::cubes::law::cube_audio_format::is_audio_content_type;
t!(mpeg_ok, {
    assert!(is_audio_content_type("audio/mpeg"));
});
t!(aacp_ok, {
    assert!(is_audio_content_type("audio/aacp"));
});
t!(ogg_audio_ok, {
    assert!(is_audio_content_type("audio/ogg"));
});
t!(wav_ok, {
    assert!(is_audio_content_type("audio/wav"));
});
t!(opus_ok, {
    assert!(is_audio_content_type("audio/opus"));
});
t!(aac_ok, {
    assert!(is_audio_content_type("audio/aac"));
});
t!(flac_ok, {
    assert!(is_audio_content_type("audio/flac"));
});
t!(application_ogg_ok, {
    assert!(is_audio_content_type("application/ogg"));
});
t!(octet_stream_ok, {
    assert!(is_audio_content_type("application/octet-stream"));
});
t!(mp2t_ok, {
    assert!(is_audio_content_type("video/mp2t"));
});
t!(params_ignored, {
    assert!(is_audio_content_type("audio/mpeg; charset=utf-8"));
});
t!(case_insensitive, {
    assert!(is_audio_content_type("AUDIO/MPEG"));
});
t!(whitespace_trimmed, {
    assert!(is_audio_content_type("  audio/mpeg  "));
});
t!(html_rejected, {
    assert!(!is_audio_content_type("text/html"));
});
t!(json_rejected, {
    assert!(!is_audio_content_type("application/json"));
});
t!(xml_rejected, {
    assert!(!is_audio_content_type("application/xml"));
});
t!(png_rejected, {
    assert!(!is_audio_content_type("image/png"));
});
t!(mp4_video_rejected, {
    assert!(!is_audio_content_type("video/mp4"));
});
t!(empty_rejected, {
    assert!(!is_audio_content_type(""));
});
t!(text_plain_rejected, {
    assert!(!is_audio_content_type("text/plain"));
});
t!(application_javascript_rejected, {
    assert!(!is_audio_content_type("application/javascript"));
});
t!(semicolon_only_rejected, {
    assert!(!is_audio_content_type(";"));
});
t!(audio_empty_subtype_ok_by_prefix, {
    assert!(is_audio_content_type("audio/"));
});
t!(leading_semicolon_rejected, {
    assert!(!is_audio_content_type("; audio/mpeg"));
});
t!(pdf_rejected, {
    assert!(!is_audio_content_type("application/pdf"));
});
t!(zip_rejected, {
    assert!(!is_audio_content_type("application/zip"));
});
t!(mpegurl_rejected, {
    assert!(!is_audio_content_type("application/vnd.apple.mpegurl"));
});
t!(audio_x_mpegurl_ok, {
    assert!(is_audio_content_type("audio/x-mpegurl"));
});
