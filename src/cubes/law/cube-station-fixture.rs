//! 🧊 CUBE: station-fixture
//! 📅 DATE: 2026-12-21
//! 🎯 PURPOSE: offline-safe station seeds used only when live catalogue is unreachable and in tests.
//! 🔲 FACES: input → none | output → Vec<Station> | errors → cannot fail
//! 🧬 KIND: Law data | REPLACE: any fixture with same type
//! 🧩 NEIGHBORS: radio-browser adapter | ⚡ PATH: built once on error event
use crate::cubes::law::cube_presets::preset_for;
use crate::cubes::law::cube_station::Station;

#[allow(clippy::too_many_arguments, reason = "compact fixture row builder keeps data readable")]
fn s(id: &str, name: &str, genre: &str, country: &str, bitrate: u32, image: &str, tags: &str, url: &str, votes: u32, clicks: u32) -> Station {
    Station {
        id: id.into(),
        name: name.into(),
        genre: genre.into(),
        country: country.into(),
        bitrate,
        image: image.into(),
        tags: tags.into(),
        url: url.into(),
        preset: preset_for(genre, tags).into(),
        votes,
        clicks,
    }
}

#[must_use]
pub fn fallback_stations() -> Vec<Station> {
    vec![
        s("rf-test-tone", "RadioFlow Test Tone", "Test", "Local", 128, "", "test tone local", "local:/test/tone.wav", 1, 1),
        s("somafm-groovesalad", "SomaFM Groove Salad", "Electronic", "United States", 128, "", "chillout ambient downtempo electronic", "https://ice1.somafm.com/groovesalad-128-mp3", 9200, 41200),
        s("somafm-dronezone", "SomaFM Drone Zone", "Ambient", "United States", 128, "", "ambient atmospheric chill", "https://ice1.somafm.com/dronezone-128-mp3", 8100, 30100),
        s("somafm-indiepop", "SomaFM Indie Pop Rocks", "Indie", "United States", 128, "", "indie pop rock", "https://ice1.somafm.com/indiepop-128-mp3", 6400, 22500),
        s("somafm-defcon", "SomaFM DEF CON Radio", "Electronic", "United States", 128, "", "electronic techno gaming", "https://ice1.somafm.com/defcon-128-mp3", 5900, 18900),
        s("somafm-metal", "SomaFM Metal Detector", "Metal", "United States", 128, "", "metal heavy rock", "https://ice1.somafm.com/metal-128-mp3", 4700, 16100),
        s("somafm-jazz", "SomaFM Sonic Universe Jazz", "Jazz", "United States", 128, "", "jazz bebop swing", "https://ice1.somafm.com/sonicuniverse-128-mp3", 4300, 15500),
        s("rp-main", "Radio Paradise Main Mix", "Rock", "United States", 128, "", "rock pop eclectic", "https://stream.radioparadise.com/aac-128", 7800, 35500),
        s("rf-synth", "RadioFlow Synthwave", "Electronic", "Local", 128, "", "electronic synthwave night", "https://ice1.somafm.com/beatblender-128-mp3", 1200, 5400),
        s("rf-lofi", "RadioFlow Lo-Fi", "Lo-Fi", "Local", 128, "", "lofi chill relax", "https://ice1.somafm.com/lush-128-mp3", 1100, 4900),
        s("rf-news", "RadioFlow News Talk", "News", "Local", 96, "", "news talk speech", "https://ice1.somafm.com/defcon-128-mp3", 800, 3200),
        s("rf-vocal", "RadioFlow Vocal FM", "Vocal", "Local", 128, "", "vocal pop soul", "https://ice1.somafm.com/fluid-128-mp3", 900, 4100),
    ]
}
