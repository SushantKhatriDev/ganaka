# ganaka

Deterministic, privacy-first scientific calculator (FX-991ES PLUS-inspired) with a Rust math and FFI core and a Flutter UI.

Created and maintained by **SushantKhatriDev**. Licensed under the **Apache License, Version 2.0** (see `LICENSE`).

## Privacy & Performance Defaults
- **Zero telemetry or tracking:** No analytics, crash reporting, third-party trackers, or cookies.
- **Opt-in history:** `historyEnabled` (`history_enabled`) defaults to `false` so calculation history stays off unless explicitly enabled by the user.
- **Bounded work & memory:** Expressions are bounded by `MAX_EXPR_BYTES` (`4096` bytes) in `ganaka_bridge` with `BigRational` arithmetic in `ganaka_core` and explicit memory release via `ganaka_free_string`.

## Repository Layout
- `crates/ganaka_core` — Expression evaluation, precedence/implicit multiplication rules, and display formatting (`Norm1`, `Norm2`, `Sci`, comma mark, fractions).
- `crates/ganaka_bridge` — C ABI (`ganaka_eval_c`, `ganaka_free_string`) built as `rlib`, `cdylib`, and `staticlib`.
- `app/` — Flutter application (`main.dart`, `GanakaBridge`, `CalculatorPrefs`, `HistoryStore`, `CalculatorScreen`, and tests).
- `scripts/build_native.sh` — Builds release `ganaka_bridge` artifacts and stages them into `app/native/`.
- `web_prototype/index.html` — Standalone FX-991ES PLUS visual/browser reference with strict CSP and no cookies or tracking.

## Rust Checks & Native Build
- `cargo fmt --check`
- `cargo clippy --all-targets -- -D warnings`
- `cargo test --workspace`
- `./scripts/build_native.sh`

## Flutter Tests (Requires Flutter SDK)
- `cd app && flutter pub get && flutter test`

## Author & License
- **Author:** SushantKhatriDev (`https://github.com/SushantKhatriDev/ganaka`)
- **License:** Apache-2.0. Any distribution or modification must retain copyright and license notices in accordance with the Apache License, Version 2.0.
