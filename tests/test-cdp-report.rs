//! 🧪 CDP report contract: 4 devices, screenshots exist, real audio/recovery/equalizer/chat/persistence verified.
#![allow(clippy::unwrap_used, clippy::expect_used)]
macro_rules! t { ($name:ident, $body:block) => { #[test] fn $name() $body }; }
fn report() -> serde_json::Value {
    serde_json::from_str(include_str!("../artifacts/screenshots/report.json")).unwrap()
}
fn device(name: &str) -> serde_json::Value {
    let r = report();
    r["devices"].as_array().unwrap().iter().find(|d| d["device"] == name).unwrap()["result"].clone()
}
t!(report_total_checks_600_plus, {
    assert!(report()["checks"].as_u64().unwrap() >= 600);
});
t!(report_zero_failed, {
    assert_eq!(report()["failed"].as_u64().unwrap(), 0);
});
t!(report_four_devices, {
    assert_eq!(report()["devices"].as_array().unwrap().len(), 4);
});
t!(desktop_checks_160_plus, {
    assert!(device("desktop")["checks"].as_array().unwrap().len() >= 160);
});
t!(tablet_checks_150_plus, {
    assert!(device("tablet")["checks"].as_array().unwrap().len() >= 150);
});
t!(mobile_checks_150_plus, {
    assert!(device("mobile")["checks"].as_array().unwrap().len() >= 150);
});
t!(car_checks_150_plus, {
    assert!(device("car")["checks"].as_array().unwrap().len() >= 150);
});
t!(desktop_audio_graph_built, {
    assert_eq!(device("desktop")["extra"]["audio"]["built"], true);
});
t!(desktop_station_playing, {
    assert_eq!(device("desktop")["extra"]["playingPhase"], "Playing");
});
t!(desktop_recovers_unexpected_pause, {
    assert_eq!(device("desktop")["extra"]["pauseRecovered"], true);
});
t!(desktop_recovers_stream_end, {
    assert_eq!(device("desktop")["extra"]["toneReconnected"], true);
});
t!(desktop_cycles_all_eight_modes, {
    assert_eq!(device("desktop")["extra"]["modeCycleOk"], true);
});
t!(desktop_now_playing_visible, {
    assert_eq!(device("desktop")["extra"]["nowPlayingVisible"], true);
});
t!(desktop_equalizer_with_station, {
    assert_eq!(device("desktop")["extra"]["eqOpen"], true);
    assert!(device("desktop")["extra"]["eqStation"].as_str().unwrap().contains("Test Tone"));
});
t!(desktop_chat_replies, {
    assert!(device("desktop")["extra"]["chatMessages"].as_u64().unwrap() >= 2);
    assert!(!device("desktop")["extra"]["lastAssistant"].as_str().unwrap().is_empty());
});
t!(desktop_audio_center_opens, {
    assert_eq!(device("desktop")["center"]["open"], true);
    assert!(!device("desktop")["center"]["title"].as_str().unwrap().is_empty());
});
t!(desktop_volume_persisted, {
    let v = device("desktop")["restored"]["restoredVolume"].as_f64().unwrap();
    assert!((v - 0.55).abs() < 0.02);
});
t!(desktop_audio_center_persisted, {
    assert_eq!(device("desktop")["restored"]["restoredAudioCenter"], true);
});
t!(desktop_chat_persisted, {
    assert!(device("desktop")["restored"]["restoredChat"].as_u64().unwrap() >= 2);
});
t!(desktop_station_restored, {
    assert!(!device("desktop")["restored"]["restoredStation"].as_str().unwrap().is_empty());
});
t!(tablet_genres_all_loaded, {
    assert_eq!(device("tablet")["extra"]["genreDialogOpen"], true);
    assert!(device("tablet")["extra"]["genreItems"].as_u64().unwrap() >= 10);
    assert!(!device("tablet")["extra"]["genreFirst"].as_str().unwrap().is_empty());
});
t!(mobile_menu_and_audio_center, {
    assert_eq!(device("mobile")["extra"]["menuOpen"], true);
    assert_eq!(device("mobile")["extra"]["audioCenterOpen"], true);
    assert!(!device("mobile")["extra"]["acTitle"].as_str().unwrap().is_empty());
});
t!(car_audio_center, {
    assert_eq!(device("car")["extra"]["audioCenterOpen"], true);
    assert!(!device("car")["extra"]["acTitle"].as_str().unwrap().is_empty());
});
t!(screenshots_exist, {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    for name in ["desktop", "tablet", "mobile", "car"] {
        let dev = device(name);
        let shots = dev["screenshots"].as_array().unwrap();
        assert!(shots.len() >= 2, "{name} needs at least 2 screenshots");
        for shot in shots {
            let rel = shot.as_str().unwrap();
            assert!(root.join(rel).exists(), "missing screenshot {rel}");
        }
    }
});
t!(no_runtime_errors_any_device, {
    for name in ["desktop", "tablet", "mobile", "car"] {
        assert!(device(name)["metrics"]["errors"].as_array().unwrap().is_empty());
    }
});
t!(no_horizontal_overflow_any_device, {
    for name in ["desktop", "tablet", "mobile", "car"] {
        let m = &device(name)["metrics"];
        assert_eq!(m["scrollWidth"], m["innerWidth"], "{name} overflow");
    }
});
t!(images_loaded_on_every_device, {
    for name in ["desktop", "tablet", "mobile", "car"] {
        assert!(device(name)["metrics"]["images"].as_u64().unwrap_or(0) >= 1, "{name} no images");
    }
});

t!(desktop_equalizer_auto_scales, {
    assert_eq!(device("desktop")["extra"]["eqAutoScaleOk"], true);
});

t!(desktop_equalizer_huge_full_width, {
    assert_eq!(device("desktop")["extra"]["eqHugeFullWidth"], true);
});

t!(desktop_quick_toolbar_gap, {
    assert!(device("desktop")["extra"]["toolbarPlayerGap"].as_f64().unwrap_or(0.0) > 6.0);
});

t!(desktop_equalizer_fills_background, {
    assert_eq!(device("desktop")["extra"]["visualizerFillsCard"], true);
});

t!(desktop_player_artwork_visible, {
    assert_eq!(device("desktop")["extra"]["playerArtwork"], true);
});

t!(desktop_autoscroll_on_station_action, {
    assert_eq!(device("desktop")["extra"]["autoScrolledToPlayer"], true);
});

t!(desktop_audio_center_eq_fits, {
    assert_eq!(device("desktop")["center"]["acEqFits"], true);
});

t!(tablet_separate_genres_and_countries_panels, {
    assert_eq!(device("tablet")["extra"]["separatePanels"], true);
    assert_eq!(device("tablet")["extra"]["genrePanelOnlyGenres"], true);
    assert_eq!(device("tablet")["extra"]["countryPanelOnlyCountries"], true);
    assert_eq!(device("tablet")["extra"]["panelHeadings"], "Genres,Countries");
    assert_eq!(device("tablet")["extra"]["countryDialogOpen"], true);
    assert_eq!(device("tablet")["extra"]["countryFocused"], true);
    assert_eq!(device("tablet")["extra"]["dialogTitle"], "Genres & Countries");
});

t!(mobile_audio_center_eq_fits, {
    assert_eq!(device("mobile")["extra"]["acEqFits"], true);
});

t!(car_audio_center_eq_fits, {
    assert_eq!(device("car")["extra"]["acEqFits"], true);
});

t!(tablet_country_names_hide_leading_the, {
    assert_eq!(device("tablet")["extra"]["countryNamesNoThe"], true);
    assert!(!device("tablet")["extra"]["countryFirst"].as_str().unwrap_or("").to_ascii_lowercase().starts_with("the "));
    assert!(!device("tablet")["extra"]["countryFirst"].as_str().unwrap_or("").is_empty());
});

t!(desktop_infinite_scroll_loads_more, {
    assert_eq!(device("desktop")["extra"]["infiniteScrollLoaded"], true);
    assert!(device("desktop")["metrics"]["tiles"].as_u64().unwrap_or(0) >= 24);
});

t!(desktop_recovers_silent_stall, {
    assert_eq!(device("desktop")["extra"]["stallRecovered"], true);
});
