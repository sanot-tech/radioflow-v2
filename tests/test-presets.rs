//! 🧪 Equalizer presets and genre matcher tests.
#![allow(clippy::unwrap_used, clippy::expect_used)]
macro_rules! t { ($name:ident, $body:block) => { #[test] fn $name() $body }; }
use radioflow::cubes::law::cube_presets::{BAND_COUNT, BAND_HZ, PRESETS, preset_by_id, preset_for};
t!(band_count_is_10, {
    assert_eq!(BAND_COUNT, 10);
});
t!(band_hz_count, {
    assert_eq!(BAND_HZ.len(), 10);
});
t!(band_hz_sorted, {
    assert!(BAND_HZ.windows(2).all(|w| w[0] < w[1]));
});
t!(band_hz_starts_31, {
    assert_eq!(BAND_HZ[0], 31);
});
t!(band_hz_ends_16k, {
    assert_eq!(BAND_HZ[9], 16_000);
});
t!(presets_at_least_16, {
    assert!(PRESETS.len() >= 16);
});
t!(first_preset_flat, {
    assert_eq!(PRESETS[0].id, "flat");
});
t!(flat_all_zero, {
    assert!(PRESETS[0].gains.iter().all(|g| *g == 0));
});
t!(unique_ids, {
    let mut ids: Vec<_> = PRESETS.iter().map(|p| p.id).collect();
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids.len(), PRESETS.len());
});
t!(unique_names, {
    let mut names: Vec<_> = PRESETS.iter().map(|p| p.name).collect();
    names.sort_unstable();
    names.dedup();
    assert_eq!(names.len(), PRESETS.len());
});
t!(all_gain_lengths_10, {
    assert!(PRESETS.iter().all(|p| p.gains.len() == 10));
});
t!(all_gains_in_range, {
    assert!(PRESETS.iter().all(|p| p.gains.iter().all(|g| (-12..=12).contains(g))));
});
t!(all_ids_lowercase, {
    assert!(PRESETS.iter().all(|p| p.id.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit())));
});
t!(all_names_nonempty, {
    assert!(PRESETS.iter().all(|p| !p.name.trim().is_empty()));
});
t!(preset_by_id_flat, {
    assert_eq!(preset_by_id("flat").unwrap().id, "flat");
});
t!(preset_by_id_case_insensitive, {
    assert_eq!(preset_by_id("ROCK").unwrap().id, "rock");
});
t!(preset_by_id_missing, {
    assert!(preset_by_id("unknown").is_none());
});
t!(preset_by_id_all, {
    for p in PRESETS {
        assert_eq!(preset_by_id(p.id).unwrap().id, p.id);
    }
});
t!(genre_rock, {
    assert_eq!(preset_for("Rock", ""), "rock");
});
t!(genre_rock_tag, {
    assert_eq!(preset_for("", "classic rock"), "rock");
});
t!(genre_jazz, {
    assert_eq!(preset_for("Jazz", ""), "jazz");
});
t!(genre_blues_jazz, {
    assert_eq!(preset_for("Blues", ""), "jazz");
});
t!(genre_news, {
    assert_eq!(preset_for("News", "talk"), "news");
});
t!(genre_talk, {
    assert_eq!(preset_for("Talk", ""), "news");
});
t!(genre_classical, {
    assert_eq!(preset_for("Classical", ""), "classical");
});
t!(genre_opera_classical, {
    assert_eq!(preset_for("Opera", ""), "classical");
});
t!(genre_electronic, {
    assert_eq!(preset_for("Techno", ""), "electronic");
});
t!(genre_house_electronic, {
    assert_eq!(preset_for("Deep House", ""), "electronic");
});
t!(genre_hiphop, {
    assert_eq!(preset_for("Hip Hop", ""), "hiphop");
});
t!(genre_rap, {
    assert_eq!(preset_for("Rap", ""), "hiphop");
});
t!(genre_metal, {
    assert_eq!(preset_for("Heavy Metal", ""), "metal");
});
t!(genre_vocal, {
    assert_eq!(preset_for("Vocal", ""), "vocal");
});
t!(genre_pop_vocal, {
    assert_eq!(preset_for("Pop", ""), "vocal");
});
t!(genre_latin, {
    assert_eq!(preset_for("Latin", ""), "latin");
});
t!(genre_salsa_latin, {
    assert_eq!(preset_for("Salsa", ""), "latin");
});
t!(genre_reggae, {
    assert_eq!(preset_for("Reggae", ""), "reggae");
});
t!(genre_acoustic, {
    assert_eq!(preset_for("Acoustic", ""), "acoustic");
});
t!(genre_ambient_acoustic, {
    assert_eq!(preset_for("Ambient", ""), "acoustic");
});
t!(genre_lofi, {
    assert_eq!(preset_for("Lo-Fi", ""), "lofi");
});
t!(genre_bass, {
    assert_eq!(preset_for("Bass", "drum and bass"), "bass");
});
t!(genre_unknown_flat, {
    assert_eq!(preset_for("Unknown", "xyz"), "flat");
});
t!(genre_case_insensitive, {
    assert_eq!(preset_for("ROCK", ""), "rock");
});
t!(genre_news_beats_rock, {
    assert_eq!(preset_for("News", "rock"), "news");
});
