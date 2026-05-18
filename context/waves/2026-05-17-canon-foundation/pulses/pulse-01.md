# Pulse 01 - Repo Foundation and Intake

Status: active

## Goal

Scaffold CANON as a TRACKER-managed Knowledge Systems repo with a Rust core,
CLI validator, seed fixture, standard docs, and dependency-intake records.

## Deliverables

- `README.md`
- `PRODUCT_PLAN.md`
- `Cargo.toml`
- `crates\canon-core`
- `crates\canon-cli`
- `fixtures\seed-canon.json`
- `context\waves\PHASES.md`
- `context\waves\2026-05-17-canon-foundation\WAVE.md`
- repo-local wave, pulse, and research skills

## Validation

```powershell
cargo fmt --check
cargo test
cargo run -p canon-cli -- validate fixtures\seed-canon.json
git grep -n "CANON" -- README.md PRODUCT_PLAN.md context\waves\PHASES.md
```
