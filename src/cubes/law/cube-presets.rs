//! 🧊 CUBE: presets
//! 📅 DATE: 2026-12-21
//! 🎯 PURPOSE: curated 10-band equalizer curves and deterministic station matching.
//! 🔲 FACES: input → genre/tags | output → preset id + gains | errors → flat fallback
//! 🧬 KIND: Law | REPLACE: swap table file, API unchanged
//! 🧩 NEIGHBORS: station parse, UI equalizer | ⚡ PATH: const lookup, no allocation
pub const BAND_COUNT: usize = 10;
pub const BAND_HZ: [u32; BAND_COUNT] = [31, 62, 125, 250, 500, 1000, 2000, 4000, 8000, 16000];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Preset {
    pub id: &'static str,
    pub name: &'static str,
    pub gains: [i8; BAND_COUNT],
}

pub const PRESETS: &[Preset] = &[
    Preset { id: "flat", name: "Flat", gains: [0, 0, 0, 0, 0, 0, 0, 0, 0, 0] },
    Preset { id: "rock", name: "Rock", gains: [-3, -2, -1, 0, 1, 2, 3, 4, 4, 3] },
    Preset { id: "pop", name: "Pop", gains: [1, 1, 0, 1, 2, 3, 2, 1, 0, 0] },
    Preset { id: "jazz", name: "Jazz", gains: [3, 2, 1, 0, 0, 1, 2, 2, 2, 1] },
    Preset { id: "classical", name: "Classical", gains: [3, 2, 1, 0, 0, 1, 1, 2, 3, 3] },
    Preset { id: "bass", name: "Bass Boost", gains: [6, 5, 3, 1, 0, -1, -2, -2, -1, 0] },
    Preset { id: "vocal", name: "Vocal", gains: [-2, -2, -1, 0, 2, 4, 3, 1, 0, -1] },
    Preset { id: "electronic", name: "Electronic", gains: [4, 3, 1, 0, -1, 1, 2, 3, 4, 4] },
    Preset { id: "hiphop", name: "Hip-Hop", gains: [5, 4, 2, 1, 0, -1, 0, 1, 2, 2] },
    Preset { id: "metal", name: "Metal", gains: [3, 2, 0, -1, -1, 0, 2, 3, 4, 4] },
    Preset { id: "news", name: "News / Talk", gains: [-4, -3, -1, 0, 2, 4, 3, 1, -1, -2] },
    Preset { id: "night", name: "Night", gains: [-4, -3, -2, 0, 1, 2, 1, 0, -1, -2] },
    Preset { id: "acoustic", name: "Acoustic", gains: [2, 1, 1, 1, 2, 2, 2, 1, 1, 0] },
    Preset { id: "latin", name: "Latin", gains: [4, 3, 1, 0, -1, 0, 1, 2, 3, 3] },
    Preset { id: "reggae", name: "Reggae", gains: [3, 2, 0, -1, 0, 1, 1, 2, 3, 3] },
    Preset { id: "lofi", name: "Lo-Fi", gains: [2, 2, 1, 0, -1, 0, 1, 0, 1, 2] },
];

#[must_use]
pub fn preset_by_id(id: &str) -> Option<&'static Preset> {
    PRESETS.iter().find(|p| p.id.eq_ignore_ascii_case(id))
}

/// Deterministic genre/tag → preset id; first matching rule wins, flat is fallback.
#[must_use]
pub fn preset_for(genre: &str, tags: &str) -> &'static str {
    let hay = format!("{} {}", genre, tags).to_ascii_lowercase();
    let rules: &[(&[&str], &str)] = &[
        (&["news", "talk", "speech"], "news"),
        (&["metal", "hardcore", "punk"], "metal"),
        (&["hip", "rap", "trap", "urban"], "hiphop"),
        (&["electronic", "techno", "house", "trance", "dance"], "electronic"),
        (&["jazz", "swing", "blues", "bebop"], "jazz"),
        (&["rock", "alternative", "indie"], "rock"),
        (&["classic", "opera", "symph", "orchestra"], "classical"),
        (&["vocal", "pop", "soul", "choir"], "vocal"),
        (&["latin", "salsa", "bossa", "reggaeton"], "latin"),
        (&["reggae", "dub"], "reggae"),
        (&["acoustic", "folk", "country", "ambient"], "acoustic"),
        (&["lofi", "lo-fi", "chill", "sleep", "relax"], "lofi"),
        (&["bass", "drum and bass", "dnb"], "bass"),
    ];
    for (needles, id) in rules {
        if needles.iter().any(|needle| hay.contains(needle)) {
            return id;
        }
    }
    "flat"
}
