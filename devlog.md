# 📖 RadioFlow v2 — Devlog

## Contents
1. [What this is](#1-what-this-is)
2. [How to run](#2-how-to-run)
3. [How to verify](#3-how-to-verify)
4. [How to change a cube](#4-how-to-change-a-cube)

## 1. What this is
RadioFlow v2 is a clean rewrite of the live Vercel RadioFlow site. It keeps the
familiar menu and features, moves to a Rust relay + vanilla-JS cube UI, runs a
real Web Audio equalizer/exciter/visualizer, upgrades AI chat, and persists all
user state in the browser.

## 2. How to run
Build and start the Rust binary:

```bash
cargo run --release --bin radioflow-relay
# open http://127.0.0.1:8787
```

Environment variables are listed in `.env.example`. Never commit `.env`.

## 3. How to verify
```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test --all-targets
cargo run --bin rf-cdp -- --url http://127.0.0.1:8787 --out artifacts/screenshots
```

## 4. How to change a cube
1. Find the cube in `registry.md` or `grep -rn "🧊 CUBE:" src ui`.
2. Keep one cube per file and keep the passport header accurate.
3. Update its tests, `aura.md`, `registry.md`, and this chapter.
4. Commit atomically in English: `feat(<cube>): ...`.
