//! 🧪 Taxonomy law and parser tests: genres/countries from Radio Browser stay clean and sorted.
#![allow(clippy::unwrap_used, clippy::expect_used)]
macro_rules! t { ($name:ident, $body:block) => { #[test] fn $name() $body }; }
use radioflow::cubes::gate::cube_taxonomy_parse::parse_taxonomy;
use radioflow::cubes::law::cube_taxonomy::TaxonomyItem;
use serde_json::json;
t!(item_basic, {
    let i = TaxonomyItem::new("rock", 10, None).unwrap();
    assert_eq!(i.name, "rock");
    assert_eq!(i.count, 10);
    assert_eq!(i.iso, None);
});
t!(item_trims_name, {
    assert_eq!(TaxonomyItem::new("  jazz  ", 5, None).unwrap().name, "jazz");
});
t!(item_blank_rejected, {
    assert!(TaxonomyItem::new("   ", 5, None).is_none());
});
t!(item_long_rejected, {
    assert!(TaxonomyItem::new(&"x".repeat(81), 5, None).is_none());
});
t!(item_max_len_ok, {
    assert!(TaxonomyItem::new(&"x".repeat(80), 5, None).is_some());
});
t!(item_iso_kept, {
    assert_eq!(TaxonomyItem::new("France", 1, Some("FR")).unwrap().iso.as_deref(), Some("FR"));
});
t!(item_iso_blank_dropped, {
    assert_eq!(TaxonomyItem::new("France", 1, Some("  ")).unwrap().iso, None);
});
t!(item_iso_long_dropped, {
    assert_eq!(TaxonomyItem::new("France", 1, Some("FRAX")).unwrap().iso, None);
});
t!(item_serde_iso_skipped_when_none, {
    let v = serde_json::to_value(TaxonomyItem::new("rock", 1, None).unwrap()).unwrap();
    assert!(v.get("iso").is_none());
});
t!(item_serde_iso_present, {
    let v = serde_json::to_value(TaxonomyItem::new("France", 1, Some("FR")).unwrap()).unwrap();
    assert_eq!(v["iso"], "FR");
});
t!(parse_tags_basic, {
    let v = json!([{"name":"pop","stationcount":5000},{"name":"rock","stationcount":3000}]);
    let items = parse_taxonomy(&v, false);
    assert_eq!(items.len(), 2);
    assert_eq!(items[0].name, "pop");
});
t!(parse_tags_sorted_by_count, {
    let v = json!([{"name":"rock","stationcount":10},{"name":"pop","stationcount":50}]);
    assert_eq!(parse_taxonomy(&v, false)[0].name, "pop");
});
t!(parse_tags_nested_sorting, {
    let v = json!([{"name":"b","stationcount":10},{"name":"a","stationcount":10}]);
    assert_eq!(parse_taxonomy(&v, false)[0].name, "a");
});
t!(parse_tags_iso_ignored, {
    let v = json!([{"name":"pop","stationcount":5,"iso_3166_1":"US"}]);
    assert_eq!(parse_taxonomy(&v, false)[0].iso, None);
});
t!(parse_countries_iso_kept, {
    let v = json!([{"name":"Germany","stationcount":5,"iso_3166_1":"DE"}]);
    assert_eq!(parse_taxonomy(&v, true)[0].iso.as_deref(), Some("DE"));
});
t!(parse_missing_count_zero, {
    let v = json!([{"name":"pop"}]);
    assert_eq!(parse_taxonomy(&v, false)[0].count, 0);
});
t!(parse_missing_name_skipped, {
    let v = json!([{"stationcount":5},{"name":"jazz","stationcount":2}]);
    assert_eq!(parse_taxonomy(&v, false).len(), 1);
});
t!(parse_blank_name_skipped, {
    let v = json!([{"name":"  ","stationcount":5}]);
    assert!(parse_taxonomy(&v, false).is_empty());
});
t!(parse_not_array_empty, {
    assert!(parse_taxonomy(&json!({"name":"x"}), false).is_empty());
});
t!(parse_null_empty, {
    assert!(parse_taxonomy(&json!(null), false).is_empty());
});
t!(parse_count_clamped_u32, {
    let v = json!([{"name":"x","stationcount":999999999999u64}]);
    assert_eq!(parse_taxonomy(&v, false)[0].count, u32::MAX);
});
t!(parse_negative_count_zero, {
    let v = json!([{"name":"x","stationcount":-5}]);
    assert_eq!(parse_taxonomy(&v, false)[0].count, 0);
});
t!(parse_unicode_tag_kept, {
    let v = json!([{"name":"джаз","stationcount":3}]);
    assert_eq!(parse_taxonomy(&v, false)[0].name, "джаз");
});
t!(parse_duplicate_names_kept_as_api, {
    let v = json!([{"name":"pop","stationcount":5},{"name":"pop","stationcount":4}]);
    assert_eq!(parse_taxonomy(&v, false).len(), 2);
});
t!(parse_long_name_skipped, {
    let v = json!([{"name": "x".repeat(81), "stationcount": 1}]);
    assert!(parse_taxonomy(&v, false).is_empty());
});
