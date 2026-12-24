//! 🧪 Architecture guards: passports, LOC limit, no timers, no panics in production sources.
use std::fs;
use std::path::{Path, PathBuf};

fn collect(dir: &Path, exts: &[&str], out: &mut Vec<PathBuf>) {
    if let Ok(entries) = fs::read_dir(dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                collect(&path, exts, out);
            } else if let Some(ext) = path.extension().and_then(|e| e.to_str())
                && exts.contains(&ext)
            {
                out.push(path);
            }
        }
    }
}

#[test]
fn file_cube_guards_cover_300_plus_invariants() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut files = Vec::new();
    collect(&root.join("src"), &["rs", "js"], &mut files);
    collect(&root.join("ui"), &["js", "css", "html"], &mut files);
    let mut guards: Vec<(String, bool, String)> = Vec::new();
    for path in &files {
        let rel = path.strip_prefix(root).unwrap_or(path).to_string_lossy().replace('\\', "/");
        if rel.contains("rf-checks.js") || rel.contains("cdp-extra.js") {
            continue;
        }
        let text = fs::read_to_string(path).unwrap_or_default();
        let lines = text.lines().count();
        let is_rs = rel.ends_with(".rs");
        let is_code = rel.ends_with(".rs") || rel.ends_with(".js") || rel.ends_with(".css") || rel.ends_with(".html");
        guards.push((format!("{rel}|passport-name"), text.contains("🧊 CUBE"), rel.clone()));
        let passport_date_ok = text.lines().any(|line| {
            if !line.contains("📅") {
                return false;
            }
            let bytes = line.as_bytes();
            bytes.windows(10).any(|w| w[0..4].iter().all(u8::is_ascii_digit) && w[4] == b'-' && w[5..7].iter().all(u8::is_ascii_digit) && w[7] == b'-' && w[8..10].iter().all(u8::is_ascii_digit))
        });
        guards.push((format!("{rel}|passport-date"), passport_date_ok, rel.clone()));
        guards.push((format!("{rel}|passport-purpose"), text.contains("🎯"), rel.clone()));
        if is_code {
            guards.push((format!("{rel}|loc<=100"), lines <= 100, format!("{lines} lines")));
        }
        if is_rs || rel.ends_with(".js") {
            let banned = ["setTimeout(", "setInterval(", "tokio::time::sleep", "tokio::time::timeout", "std::thread::sleep", ".timeout(", "park_timeout"];
            let hit = banned.iter().find(|b| text.contains(**b)).copied().unwrap_or("");
            guards.push((format!("{rel}|no-timers"), hit.is_empty(), hit.to_owned()));
        }
        if is_rs {
            let banned = [".unwrap(", ".expect(", "panic!(", "todo!(", "unimplemented!(", "unsafe {"];
            let hit = banned.iter().find(|b| text.contains(**b)).copied().unwrap_or("");
            guards.push((format!("{rel}|no-panics-or-unsafe"), hit.is_empty(), hit.to_owned()));
            guards.push((format!("{rel}|forbid-unsafe-or-lib"), text.contains("forbid(unsafe_code)") || !rel.starts_with("src/lib"), String::new()));
        }
    }
    let failures: Vec<String> = guards.iter().filter(|(_, passed, _)| !*passed).map(|(name, _, detail)| format!("{name} => {detail}")).collect();
    assert!(guards.len() >= 300, "expected 300+ guards, got {}", guards.len());
    assert!(failures.is_empty(), "guard failures ({}):\n{}", failures.len(), failures.join("\n"));
}
#[test]
fn docs_and_audit_files_exist() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    for rel in ["CONTEXT.md", "registry.md", "aura.md", "devlog.md", "plan.md", "docs/audit/NUANCES.md", "docs/audit/FEATURE_PARITY.md", "docs/audit/OLD_CODE_AUDIT.md"] {
        assert!(root.join(rel).exists(), "missing {rel}");
    }
}
#[test]
fn every_static_include_exists() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let source = fs::read_to_string(root.join("src/cubes/pump/cube-static-manifest.rs")).unwrap();
    let mut count = 0;
    for marker in ["include_str!(\"../../../ui/"] {
        for chunk in source.split(marker).skip(1) {
            let path = chunk.split('"').next().unwrap_or("");
            assert!(root.join("ui").join(path).exists(), "missing embedded UI file {path}");
            count += 1;
        }
    }
    assert!(count >= 60, "expected 60+ embedded UI files, got {count}");
}
