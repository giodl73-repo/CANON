# Pulse 01 - Repo foundation and intake

## Intent

Create FLORA as a Knowledge Systems repo with a minimal validation core and seed
fixture for plant-life records.

## Work

- Add README and product plan.
- Add Rust workspace with `flora-core` and `flora-cli`.
- Add `fixtures\seed-flora.json`.
- Add repo-local wave, pulse, and research skills.
- Update TRACKER dependency intake and submodule records.

## Validation

```powershell
cargo fmt --check
cargo test
cargo run -p flora-cli -- validate fixtures\seed-flora.json
git grep -n "FLORA" -- README.md PRODUCT_PLAN.md context\waves\PHASES.md
```
