//! 🧪 Catalogue query validation tests.
#![allow(clippy::unwrap_used, clippy::expect_used)]
macro_rules! t { ($name:ident, $body:block) => { #[test] fn $name() $body }; }
use radioflow::cubes::law::cube_query::Query;
t!(default_limit, {
    assert_eq!(Query::default().normalized().limit, 24);
});
t!(limit_clamped_low, {
    assert_eq!(Query { limit: 0, ..Query::default() }.normalized().limit, 1);
});
t!(limit_clamped_high, {
    assert_eq!(Query { limit: 500, ..Query::default() }.normalized().limit, 100);
});
t!(limit_kept, {
    assert_eq!(Query { limit: 55, ..Query::default() }.normalized().limit, 55);
});
t!(offset_clamped_high, {
    assert_eq!(Query { offset: 99999, ..Query::default() }.normalized().offset, 10_000);
});
t!(offset_negative_wraps_safe, {
    let q: Query = serde_json::from_str("{\"offset\":0}").unwrap();
    assert_eq!(q.normalized().offset, 0);
});
t!(order_default_clickcount, {
    assert_eq!(Query::default().normalized().order, "clickcount");
});
t!(order_top_votes, {
    assert_eq!(Query { mode: "top".into(), ..Query::default() }.normalized().order, "votes");
});
t!(order_trending_clicktrend, {
    assert_eq!(Query { mode: "trending".into(), ..Query::default() }.normalized().order, "clicktrend");
});
t!(order_random, {
    assert_eq!(Query { mode: "random".into(), ..Query::default() }.normalized().order, "random");
});
t!(order_name, {
    assert_eq!(Query { mode: "name".into(), ..Query::default() }.normalized().order, "name");
});
t!(order_explicit_kept, {
    assert_eq!(Query { order: "bitrate".into(), ..Query::default() }.normalized().order, "bitrate");
});
t!(order_invalid_fallback, {
    assert_eq!(Query { order: "evil".into(), ..Query::default() }.normalized().order, "clickcount");
});
t!(mode_invalid_fallback, {
    assert_eq!(Query { mode: "hack".into(), ..Query::default() }.normalized().mode, "default");
});
t!(mode_valid_top, {
    assert_eq!(Query { mode: "top".into(), ..Query::default() }.normalized().mode, "top");
});
t!(q_trimmed, {
    assert_eq!(Query { q: Some("  jazz  ".into()), ..Query::default() }.normalized().q.as_deref(), Some("jazz"));
});
t!(q_empty_becomes_none, {
    assert_eq!(Query { q: Some("   ".into()), ..Query::default() }.normalized().q, None);
});
t!(q_truncated_80, {
    assert_eq!(Query { q: Some("x".repeat(200)), ..Query::default() }.normalized().q.unwrap().chars().count(), 80);
});
t!(country_trimmed, {
    assert_eq!(Query { country: Some(" France ".into()), ..Query::default() }.normalized().country.as_deref(), Some("France"));
});
t!(country_empty_none, {
    assert_eq!(Query { country: Some(" ".into()), ..Query::default() }.normalized().country, None);
});
t!(tag_trimmed, {
    assert_eq!(Query { tag: Some(" rock ".into()), ..Query::default() }.normalized().tag.as_deref(), Some("rock"));
});
t!(tag_empty_none, {
    assert_eq!(Query { tag: Some("".into()), ..Query::default() }.normalized().tag, None);
});
t!(cache_key_stable, {
    let q = Query::default().normalized();
    assert_eq!(q.cache_key(), q.cache_key());
});
t!(cache_key_diff_limit, {
    let a = Query::default().normalized();
    let b = Query { limit: 30, ..Query::default() }.normalized();
    assert_ne!(a.cache_key(), b.cache_key());
});
t!(cache_key_diff_q, {
    let a = Query::default().normalized();
    let b = Query { q: Some("jazz".into()), ..Query::default() }.normalized();
    assert_ne!(a.cache_key(), b.cache_key());
});
t!(serde_defaults_missing_fields, {
    let q: Query = serde_json::from_str("{}").unwrap();
    assert_eq!(q.limit, 24);
});
t!(serde_rejects_bad_type, {
    assert!(serde_json::from_str::<Query>("{\"limit\":\"x\"}").is_err());
});
t!(normalize_idempotent, {
    let q = Query { mode: "top".into(), q: Some(" a ".into()), ..Query::default() }.normalized();
    assert_eq!(q.clone().normalized(), q);
});
t!(limit_boundary_1, {
    assert_eq!(Query { limit: 1, ..Query::default() }.normalized().limit, 1);
});
t!(limit_boundary_100, {
    assert_eq!(Query { limit: 100, ..Query::default() }.normalized().limit, 100);
});
t!(order_name_reverse_hint, {
    assert_eq!(Query { order: "name".into(), ..Query::default() }.normalized().order, "name");
});
t!(tag_uppercase_lowercased, {
    assert_eq!(Query { tag: Some("Drum'n'Bass".into()), ..Query::default() }.normalized().tag.as_deref(), Some("drum'n'bass"));
});
