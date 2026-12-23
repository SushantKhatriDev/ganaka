# AGENTS.md — `ganaka`

## Overview
`ganaka` is a scientific calculator workspace split into:
- `crates/ganaka_core`: Lexer, Pratt parser, AST, evaluator (`BigRational` exact arithmetic + `f64` approximations), and formatting engine (`Norm1`, `Norm2`, `Sci(n)`, `.` / `,` decimal marks, round-half-to-even at up to 10 significant digits).
- `crates/ganaka_bridge`: Bridge API (`BridgeDisplayMode`, `eval_formatted`) exposing core evaluation and formatting to the Flutter UI layer.

## Core Invariants
- Preserve exact `BigRational` (`num-bigint` / `num-rational`) evaluation whenever operations stay exact; avoid binary-float drift when formatting `Value::Exact`.
- Round ties with round-half-to-even at up to 10 significant digits (`MAX_SIG_DIGITS = 10`).
- Respect `DisplayMode::Norm1`, `DisplayMode::Norm2`, and `DisplayMode::Sci(n)` thresholds and decimal mark localization (`.` vs `,`).

## Verification & CI Commands
Run the checks enforced in `.github/workflows/ci.yml`:

cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test --workspace

## Privacy & Storage Policy
- **No trackers or cookies:** The app and crates must not include analytics SDKs, ad/telemetry trackers, or cookies.
- **Opt-in calculation history only:** Calculation history is disabled by default. Persisting history requires an explicit user toggle/permission (`history_enabled = false` by default), and clearing/disabling history immediately stops saving new entries.

## Privacy & Storage Policy
- **No trackers or cookies:** The app and crates must not include analytics SDKs, ad/telemetry trackers, or cookies.
- **Opt-in calculation history only:** Calculation history is disabled by default (`history_enabled = false`). Persisting history requires explicit user consent/toggle, and disabling or clearing history immediately stops storing entries.
