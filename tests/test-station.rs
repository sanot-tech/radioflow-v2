//! 🧪 Station law and radio-browser parsing tests.
#![allow(clippy::unwrap_used, clippy::expect_used)]
macro_rules! t { ($name:ident, $body:block) => { #[test] fn $name() $body }; }
use radioflow::cubes::gate::cube_radio_browser_parse::parse_station;
use radioflow::cubes::law::cube_station::{clean_station_name, sanitize_text};
use serde_json::json;
t!(clean_basic, {
    assert_eq!(clean_station_name("Radio Paradise"), "Radio Paradise");
});
t!(clean_bitrate_split, {
    assert_eq!(clean_station_name("Radio Paradise 320 kbps"), "Radio Paradise");
});
t!(clean_bitrate_joined, {
    assert_eq!(clean_station_name("Radio Paradise 128kbps"), "Radio Paradise");
});
t!(clean_frequency, {
    assert_eq!(clean_station_name("FM 87.5 MHz"), "FM");
});
t!(clean_frequency_joined, {
    assert_eq!(clean_station_name("Jazz 101.1mhz"), "Jazz");
});
t!(clean_ordinal, {
    assert_eq!(clean_station_name("No 1 Hits"), "No Hits");
});
t!(clean_hash_number, {
    assert_eq!(clean_station_name("#1 Rock"), "Rock");
});
t!(clean_ampersand, {
    assert_eq!(clean_station_name("rock & roll"), "Rock & Roll");
});
t!(clean_special_chars, {
    assert_eq!(clean_station_name("Fréquence—Plus!"), "Fr Quence Plus");
});
t!(clean_empty_fallback, {
    assert_eq!(clean_station_name("   "), "Radio");
});
t!(clean_punctuation_only, {
    assert_eq!(clean_station_name("***"), "Radio");
});
t!(clean_apostrophe, {
    assert_eq!(clean_station_name("rock 'n' roll"), "Rock 'n' Roll");
});
t!(clean_numbers_inside_words_kept, {
    assert_eq!(clean_station_name("Radio 80s"), "Radio 80s");
});
t!(clean_tabs_newlines, {
    assert_eq!(clean_station_name("Radio\tFlow\nLive"), "Radio Flow Live");
});
t!(clean_single_letter_caps, {
    assert_eq!(clean_station_name("jazz fm"), "Jazz Fm");
});
t!(clean_already_upper, {
    assert_eq!(clean_station_name("RTL"), "RTL");
});
t!(clean_multi_spaces, {
    assert_eq!(clean_station_name("Radio    Paradise"), "Radio Paradise");
});
t!(sanitize_strips_controls, {
    assert_eq!(sanitize_text("a\u{0}b\u{7}c", 10), "abc");
});
t!(sanitize_truncates, {
    assert_eq!(sanitize_text("abcdef", 3), "abc");
});
t!(sanitize_unicode_count, {
    assert_eq!(sanitize_text("привет", 3), "при");
});
t!(sanitize_empty, {
    assert_eq!(sanitize_text("", 10), "");
});
fn raw() -> serde_json::Value {
    json!({"stationuuid":"id-1","name":"Jazz FM","url_resolved":"https://example.com/stream","tags":"jazz,swing","country":"USA","bitrate":128,"favicon":"https://example.com/i.png","votes":10,"clickcount":20})
}
t!(parse_valid_fields, {
    let s = parse_station(&raw()).unwrap();
    assert_eq!(s.id, "id-1");
    assert_eq!(s.name, "Jazz FM");
    assert_eq!(s.country, "USA");
});
t!(parse_genre_from_tags, {
    assert_eq!(parse_station(&raw()).unwrap().genre, "jazz");
});
t!(parse_preset_match, {
    assert_eq!(parse_station(&raw()).unwrap().preset, "jazz");
});
t!(parse_bitrate, {
    assert_eq!(parse_station(&raw()).unwrap().bitrate, 128);
});
t!(parse_votes_clicks, {
    let s = parse_station(&raw()).unwrap();
    assert_eq!(s.votes, 10);
    assert_eq!(s.clicks, 20);
});
t!(parse_favicon_kept, {
    assert_eq!(parse_station(&raw()).unwrap().image, "https://example.com/i.png");
});
t!(parse_missing_id, {
    let mut v = raw();
    v["stationuuid"] = json!("");
    assert!(parse_station(&v).is_none());
});
t!(parse_missing_name, {
    let mut v = raw();
    v["name"] = json!("  ");
    assert!(parse_station(&v).is_none());
});
t!(parse_missing_url, {
    let mut v = raw();
    v["url_resolved"] = json!("");
    v["url"] = json!("");
    assert!(parse_station(&v).is_none());
});
t!(parse_bad_scheme, {
    let mut v = raw();
    v["url_resolved"] = json!("ftp://example.com/a");
    assert!(parse_station(&v).is_none());
});
t!(parse_private_ip_url, {
    let mut v = raw();
    v["url_resolved"] = json!("http://127.0.0.1/a");
    assert!(parse_station(&v).is_none());
});
t!(parse_fallback_url_field, {
    let mut v = raw();
    v["url_resolved"] = json!("");
    v["url"] = json!("https://fallback.example/stream");
    assert_eq!(parse_station(&v).unwrap().url, "https://fallback.example/stream");
});
t!(parse_empty_tags_unknown, {
    let mut v = raw();
    v["tags"] = json!("");
    assert_eq!(parse_station(&v).unwrap().genre, "Unknown");
});
t!(parse_empty_country_unknown, {
    let mut v = raw();
    v["country"] = json!("");
    assert_eq!(parse_station(&v).unwrap().country, "Unknown");
});
t!(parse_non_http_favicon_cleared, {
    let mut v = raw();
    v["favicon"] = json!("data:image/png;base64,xx");
    assert_eq!(parse_station(&v).unwrap().image, "");
});
t!(parse_bitrate_clamped, {
    let mut v = raw();
    v["bitrate"] = json!(999999);
    assert_eq!(parse_station(&v).unwrap().bitrate, 2000);
});
t!(parse_control_chars_stripped, {
    let mut v = raw();
    v["name"] = json!("Jazz\u{0}FM");
    assert_eq!(parse_station(&v).unwrap().name, "JazzFM");
});
t!(station_type_clone_eq, {
    let s = parse_station(&raw()).unwrap();
    assert_eq!(s.clone(), s);
});
t!(clean_keeps_digits_word, {
    assert_eq!(clean_station_name("Studio 54"), "Studio 54");
});
t!(genre_mixed_case_lowercased, {
    let mut v = raw();
    v["tags"] = json!("Drum'n'Bass, electronic");
    assert_eq!(parse_station(&v).unwrap().genre, "drum'n'bass");
});

t!(parse_skips_hls_manifest_url, {
    let mut v = raw();
    v["url_resolved"] = json!("https://live.example.com/master.m3u8");
    assert!(parse_station(&v).is_none());
});
t!(parse_skips_hls_flag, {
    let mut v = raw();
    v["hls"] = json!(1);
    assert!(parse_station(&v).is_none());
});
t!(parse_skips_playlist_files, {
    for u in ["https://example.com/listen.pls", "https://example.com/stream.m3u", "https://example.com/a.xspf"] {
        let mut v = raw();
        v["url_resolved"] = json!(u);
        assert!(parse_station(&v).is_none(), "{u}");
    }
});
t!(parse_keeps_mp3_stream, {
    assert!(parse_station(&raw()).is_some());
});
