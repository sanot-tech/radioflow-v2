//! 🧪 Playable stream URL law tests.
#![allow(clippy::unwrap_used, clippy::expect_used)]
macro_rules! t { ($name:ident, $body:block) => { #[test] fn $name() $body }; }
use axum::http::{HeaderMap, HeaderValue, StatusCode, Version, header};
use radioflow::cubes::law::cube_stream_url::is_playable_stream;
use radioflow::cubes::pump::cube_http::compressible;

t!(mp3_ok, {
    assert!(is_playable_stream("https://example.com/stream"));
});
t!(mp3_ext_ok, {
    assert!(is_playable_stream("https://example.com/live.mp3"));
});
t!(query_ok, {
    assert!(is_playable_stream("https://example.com/stream?quality=128"));
});
t!(hls_rejected, {
    assert!(!is_playable_stream("https://example.com/master.m3u8"));
});
t!(hls_query_rejected, {
    assert!(!is_playable_stream("https://example.com/master.m3u8?token=1"));
});
t!(hls_upper_rejected, {
    assert!(!is_playable_stream("https://example.com/MASTER.M3U8"));
});
t!(m3u_rejected, {
    assert!(!is_playable_stream("https://example.com/radio.m3u"));
});
t!(pls_rejected, {
    assert!(!is_playable_stream("https://example.com/radio.pls"));
});
t!(asx_rejected, {
    assert!(!is_playable_stream("https://example.com/radio.asx"));
});
t!(xspf_rejected, {
    assert!(!is_playable_stream("https://example.com/radio.xspf"));
});
t!(ram_rejected, {
    assert!(!is_playable_stream("https://example.com/radio.ram"));
});
t!(smil_rejected, {
    assert!(!is_playable_stream("https://example.com/radio.smil"));
});
t!(ftp_rejected, {
    assert!(!is_playable_stream("ftp://example.com/stream"));
});
t!(bad_url_rejected, {
    assert!(!is_playable_stream("not a url"));
});
t!(empty_rejected, {
    assert!(!is_playable_stream(""));
});

fn headers(ct: &str) -> HeaderMap {
    let mut h = HeaderMap::new();
    h.insert(header::CONTENT_TYPE, HeaderValue::from_str(ct).unwrap());
    h
}
t!(audio_not_compressed, {
    let h = headers("audio/mpeg");
    assert!(!compressible(StatusCode::OK, Version::HTTP_11, &h, &Default::default()));
});
t!(wav_not_compressed, {
    let h = headers("audio/wav");
    assert!(!compressible(StatusCode::OK, Version::HTTP_11, &h, &Default::default()));
});
t!(image_not_compressed, {
    let h = headers("image/png");
    assert!(!compressible(StatusCode::OK, Version::HTTP_11, &h, &Default::default()));
});
t!(octet_not_compressed, {
    let h = headers("application/octet-stream");
    assert!(!compressible(StatusCode::OK, Version::HTTP_11, &h, &Default::default()));
});
t!(html_compressed, {
    let h = headers("text/html; charset=utf-8");
    assert!(compressible(StatusCode::OK, Version::HTTP_11, &h, &Default::default()));
});
t!(js_compressed, {
    let h = headers("text/javascript; charset=utf-8");
    assert!(compressible(StatusCode::OK, Version::HTTP_11, &h, &Default::default()));
});
t!(json_compressed, {
    let h = headers("application/json");
    assert!(compressible(StatusCode::OK, Version::HTTP_11, &h, &Default::default()));
});
t!(error_not_compressed, {
    let h = headers("text/plain");
    assert!(!compressible(StatusCode::BAD_GATEWAY, Version::HTTP_11, &h, &Default::default()));
});
