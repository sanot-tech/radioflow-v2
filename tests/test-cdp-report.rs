//! 🧪 CDP report contract: device screenshots exist, 480+ checks passed, audio and persistence verified.
#![allow(clippy::unwrap_used, clippy::expect_used)]
macro_rules! t { ($name:ident, $body:block) => { #[test] fn $name() $body }; }
fn report() -> serde_json::Value {
    serde_json::from_str(include_str!("../artifacts/screenshots/report.json")).unwrap()
}
fn device(name: &str) -> serde_json::Value {
    let r = report();
    r["devices"].as_array().unwrap().iter().find(|d| d["device"] == name).unwrap()["result"].clone()
}
t!(report_total_checks_480_plus, {
    assert!(report()["checks"].as_u64().unwrap() >= 480);
});
t!(report_zero_failed, {
    assert_eq!(report()["failed"].as_u64().unwrap(), 0);
});
t!(report_three_devices, {
    assert_eq!(report()["devices"].as_array().unwrap().len(), 3);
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
t!(desktop_audio_graph_built, {
    assert_eq!(device("desktop")["extra"]["audio"]["built"], true);
});
t!(desktop_audio_playing, {
    assert_eq!(device("desktop")["extra"]["playingPhase"], "playing");
});
t!(desktop_eq_open, {
    assert_eq!(device("desktop")["extra"]["eqOpen"], true);
});
t!(desktop_chat_replies, {
    assert!(device("desktop")["extra"]["chatMessages"].as_u64().unwrap() >= 2);
    assert!(!device("desktop")["extra"]["lastAssistant"].as_str().unwrap().is_empty());
});
t!(desktop_restored_station, {
    assert!(!device("desktop")["restored"]["restoredStation"].as_str().unwrap().is_empty());
});
t!(desktop_restored_volume, {
    let v = device("desktop")["restored"]["restoredVolume"].as_f64().unwrap();
    assert!((v - 0.55).abs() < 0.02);
});
t!(desktop_restored_eq_open, {
    assert_eq!(device("desktop")["restored"]["restoredEqOpen"], true);
});
t!(desktop_restored_chat, {
    assert!(device("desktop")["restored"]["restoredChat"].as_u64().unwrap() >= 2);
});
t!(desktop_storage_key, {
    assert!(device("desktop")["restored"]["storageKeys"].as_array().unwrap().iter().any(|v| v == "radioflow.v2.state"));
});
t!(mobile_menu_and_eq, {
    assert_eq!(device("mobile")["extra"]["menuOpen"], true);
    assert_eq!(device("mobile")["extra"]["eqOpen"], true);
});
t!(tablet_eq_open, {
    assert_eq!(device("tablet")["extra"]["eqOpen"], true);
});
t!(screenshots_exist, {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    for name in ["desktop", "tablet", "mobile"] {
        for shot in device(name)["screenshots"].as_array().unwrap() {
            let rel = shot.as_str().unwrap();
            assert!(root.join(rel).exists(), "missing screenshot {rel}");
        }
    }
});
t!(no_runtime_errors_any_device, {
    for name in ["desktop", "tablet", "mobile"] {
        assert!(device(name)["metrics"]["errors"].as_array().unwrap().is_empty());
    }
});
t!(no_horizontal_overflow_any_device, {
    for name in ["desktop", "tablet", "mobile"] {
        let m = &device(name)["metrics"];
        assert_eq!(m["scrollWidth"], m["innerWidth"]);
    }
});
