# Contributing

1. **One cube = one file** with a passport (`🧊 CUBE`, `📅 DATE`, `🎯 PURPOSE`),
   keep code files ≤100 lines, split rather than grow.
2. **Event-driven only:** no `sleep`, `timeout`, `setTimeout`, `setInterval` or
   polling in production code. Communicate via ports or DOM events.
3. **English only** in code, comments, commits, docs and UI. Conventional Commits
   in English; one commit = one cube change; branch + PR, no direct push to `main`.
4. **Tests before commit:** `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`,
   `cargo test --all-targets`, and `rf-cdp` against a live relay after UI changes.
5. Update `registry.md`, `aura.md`, `devlog.md` and `docs/audit/NUANCES.md` when a
   nuance or cube changes. Never drop a user-facing nuance silently.
6. No secrets, no analytics, no external fonts/scripts in the UI.
