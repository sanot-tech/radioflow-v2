//! 🧊 CUBE: rf-cdp | 📅 2026-12-21 | 🎯 native CDP runner: device screenshots, checks, audio recovery and persistence.
//! 🔲 FACES: input → --url/--out | output → PNGs + report.json + console summary | errors → exit code 1
//! 🧬 KIND: Pump (audit) | REPLACE: device table can grow without touching checks
//! 🧩 NEIGHBORS: cdp-device, cdp helpers, JS scripts | ⚡ PATH: CDP events + rAF waits, zero sleep/timeouts
#[path = "../cdp/cdp-device.rs"]
mod cdp_device;
use std::path::PathBuf;

fn arg(args: &[String], key: &str, default: &str) -> String {
    args.iter().position(|a| a == key).and_then(|i| args.get(i + 1)).cloned().unwrap_or_else(|| default.to_owned())
}

#[tokio::main]
async fn main() {
    let args: Vec<String> = std::env::args().collect();
    let url = arg(&args, "--url", "http://127.0.0.1:8787");
    let out = PathBuf::from(arg(&args, "--out", "artifacts/screenshots"));
    let devices = [("desktop", 1440u32, 900u32, false), ("tablet", 820, 1180, true), ("mobile", 390, 844, true), ("car", 1024, 600, true)];
    let mut report = Vec::new();
    let mut total = 0usize;
    let mut failed = 0usize;
    for (name, width, height, mobile) in devices {
        match cdp_device::audit_device(&url, &out, name, width, height, mobile).await {
            Ok(result) => {
                let checks = result.get("checks").and_then(|v| v.as_array()).cloned().unwrap_or_default();
                let fails = checks.iter().filter(|c| c.get("pass").and_then(|p| p.as_bool()) == Some(false)).count();
                total += checks.len();
                failed += fails;
                println!("[{name}] checks={} failed={} screenshots={}", checks.len(), fails, result.get("screenshots").and_then(|v| v.as_array()).map_or(0, Vec::len));
                for c in checks.iter().filter(|c| c.get("pass").and_then(|p| p.as_bool()) == Some(false)) {
                    println!("  FAIL: {} — {}", c.get("name").and_then(|v| v.as_str()).unwrap_or("?"), c.get("detail").and_then(|v| v.as_str()).unwrap_or(""));
                }
                report.push(serde_json::json!({ "device": name, "width": width, "height": height, "result": result }));
            }
            Err(error) => {
                eprintln!("[{name}] ERROR: {error}");
                failed += 1;
                report.push(serde_json::json!({ "device": name, "error": error }));
            }
        }
    }
    let summary = serde_json::json!({ "url": url, "checks": total, "failed": failed, "devices": report });
    if let Err(error) = std::fs::create_dir_all(&out) {
        eprintln!("out dir error: {error}");
        std::process::exit(1);
    }
    let path = out.join("report.json");
    if let Err(error) = std::fs::write(&path, serde_json::to_string_pretty(&summary).unwrap_or_default()) {
        eprintln!("report write error: {error}");
        std::process::exit(1);
    }
    println!("TOTAL checks={total} failed={failed} report={}", path.display());
    if failed > 0 {
        std::process::exit(1);
    }
}
