# Pulse 08: PITFALL policy retention

## Goal

Convert the remaining open PITFALL entries into retained test coverage for
capability expansion and publisher/registry authority boundaries.

## Changes

- Added `Test` fields for `FLORA-PF-03` and `FLORA-PF-04`.
- Added `crates/flora-cli/tests/pitfall_policy.rs` to cite `FLORA-PF-03` and
  `FLORA-PF-04`.
- Kept `FLORA-PF-01` and `FLORA-PF-02` covered by the existing
  `flora-core` validator tests.

## Validation

```powershell
C:\Users\giodl\.cargo\bin\cargo.exe fmt --check
C:\Users\giodl\.cargo\bin\cargo.exe test -p flora-cli --test pitfall_policy
C:\Users\giodl\.cargo\bin\cargo.exe test
C:\Users\giodl\.cargo\bin\cargo.exe run -p flora-cli -- validate fixtures\seed-flora.json
C:\Users\giodl\.cargo\bin\cargo.exe run -p flora-cli -- validate fixtures\consumers\banish-nature-rite-gamepack.json
C:\Users\giodl\.cargo\bin\cargo.exe run -p flora-cli -- validate fixtures\consumers\banish-panel-loop-gamepack.json
C:\Users\giodl\.cargo\bin\cargo.exe run --manifest-path C:\src\TRACKER\repos\standards-protocols\pitfall\Cargo.toml -q -p pitfall-cli -- C:\src\TRACKER\repos\knowledge-systems\flora --format json
python C:\src\TRACKER\repos\standards-protocols\pitfall\tools\check_pitfall.py C:\src\TRACKER\repos\knowledge-systems\flora
git diff --check
```
