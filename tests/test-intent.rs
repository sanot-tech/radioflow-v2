//! 🧪 Deterministic chat intent tests.
#![allow(clippy::unwrap_used, clippy::expect_used)]
macro_rules! t { ($name:ident, $body:block) => { #[test] fn $name() $body }; }
use radioflow::cubes::law::cube_chat_intent::{Intent, detect, fallback_reply};
t!(empty_intent, {
    assert_eq!(detect(""), Intent::default());
});
t!(play_jazz, {
    let i = detect("play jazz");
    assert_eq!(i.search.as_deref(), Some("jazz"));
    assert!(i.play);
    assert_eq!(i.eq, None);
});
t!(play_rock, {
    let i = detect("play rock radio");
    assert_eq!(i.search.as_deref(), Some("rock radio"));
    assert!(i.play);
});
t!(play_bass_is_search_not_eq, {
    let i = detect("play bass");
    assert_eq!(i.search.as_deref(), Some("bass"));
    assert_eq!(i.eq, None);
});
t!(put_on_ambient, {
    let i = detect("put on ambient");
    assert_eq!(i.search.as_deref(), Some("ambient"));
    assert!(i.play);
});
t!(listen_to_jazz, {
    let i = detect("listen to jazz");
    assert!(i.play);
    assert_eq!(i.search.as_deref(), Some("jazz"));
});
t!(russian_play, {
    let i = detect("включи джаз");
    assert!(i.play);
    assert_eq!(i.search.as_deref(), Some("джаз"));
});
t!(russian_put, {
    let i = detect("поставь рок");
    assert!(i.play);
    assert_eq!(i.search.as_deref(), Some("рок"));
});
t!(play_quoted, {
    let i = detect("play \"smooth jazz\"");
    assert_eq!(i.search.as_deref(), Some("smooth jazz"));
});
t!(play_trailing_bang, {
    let i = detect("play jazz!");
    assert_eq!(i.search.as_deref(), Some("jazz"));
});
t!(play_uppercase, {
    let i = detect("PLAY JAZZ");
    assert_eq!(i.search.as_deref(), Some("jazz"));
    assert!(i.play);
});
t!(play_empty_noop, {
    let i = detect("play ");
    assert_eq!(i.search, None);
    assert!(!i.play);
});
t!(find_jazz, {
    let i = detect("find jazz");
    assert_eq!(i.search.as_deref(), Some("jazz"));
    assert!(!i.play);
});
t!(search_rock, {
    let i = detect("search rock");
    assert_eq!(i.search.as_deref(), Some("rock"));
});
t!(russian_find, {
    let i = detect("найди джаз");
    assert_eq!(i.search.as_deref(), Some("джаз"));
});
t!(bass_eq, {
    assert_eq!(detect("bass boost").eq.as_deref(), Some("bass"));
});
t!(russian_bass_eq, {
    assert_eq!(detect("добавь бас").eq.as_deref(), Some("bass"));
});
t!(vocal_eq, {
    assert_eq!(detect("vocal preset").eq.as_deref(), Some("vocal"));
});
t!(rock_eq, {
    assert_eq!(detect("make it rock").eq.as_deref(), Some("rock"));
});
t!(jazz_eq, {
    assert_eq!(detect("jazz eq").eq.as_deref(), Some("jazz"));
});
t!(news_eq, {
    assert_eq!(detect("news eq").eq.as_deref(), Some("news"));
});
t!(night_eq, {
    assert_eq!(detect("night mode").eq.as_deref(), Some("night"));
});
t!(electronic_eq, {
    assert_eq!(detect("electronic preset").eq.as_deref(), Some("electronic"));
});
t!(flat_eq, {
    assert_eq!(detect("flat").eq.as_deref(), Some("flat"));
});
t!(russian_flat, {
    assert_eq!(detect("сделай ровно").eq.as_deref(), Some("flat"));
});
t!(favorites_nav, {
    let i = detect("open favorites");
    assert_eq!(i.path.as_deref(), Some("/favorites"));
});
t!(russian_favorites, {
    assert_eq!(detect("открой избранное").path.as_deref(), Some("/favorites"));
});
t!(genres_nav, {
    assert_eq!(detect("genres").path.as_deref(), Some("/genres"));
});
t!(countries_nav, {
    assert_eq!(detect("countries").path.as_deref(), Some("/countries"));
});
t!(trending_nav, {
    assert_eq!(detect("show trending").path.as_deref(), Some("/genre/trending"));
});
t!(top_nav, {
    assert_eq!(detect("top stations").path.as_deref(), Some("/genre/top-vote"));
});
t!(guide_nav, {
    assert_eq!(detect("open guide").path.as_deref(), Some("/guide"));
});
t!(fallback_play_count, {
    let i = detect("play jazz");
    assert!(fallback_reply(&i, 3).to_lowercase().contains("playing"));
});
t!(fallback_play_zero, {
    let i = detect("play jazz");
    assert!(fallback_reply(&i, 0).to_lowercase().contains("could not"));
});
t!(fallback_eq, {
    let i = detect("bass boost");
    assert!(fallback_reply(&i, 0).contains("bass"));
});
t!(fallback_nav, {
    let i = detect("open favorites");
    assert!(fallback_reply(&i, 0).contains("/favorites"));
});
t!(fallback_search, {
    let i = detect("find jazz");
    assert!(fallback_reply(&i, 4).contains("4 stations"));
});
t!(fallback_no_result, {
    let i = Intent::default();
    assert!(fallback_reply(&i, 0).contains("could not find"));
});
t!(plain_text_becomes_search, {
    let i = detect("smooth jazz");
    assert_eq!(i.search.as_deref(), Some("smooth jazz"));
});
t!(play_priority_over_eq, {
    let i = detect("play night jazz");
    assert!(i.play);
    assert_eq!(i.search.as_deref(), Some("night jazz"));
});
t!(intent_clone_eq, {
    let i = detect("bass boost");
    assert_eq!(i.clone(), i);
});
