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

## Battery & RAM Guardrails
- Enforce input size limits (`MAX_EXPR_BYTES`) at the bridge boundary to bound CPU work and heap allocations.
- Keep evaluation on-demand with no background threads, polling loops, or telemetry tasks.
- Always free FFI-allocated strings via `ganaka_free_string` to prevent native memory leaks.
