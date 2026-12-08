# Pulse 06: PITFALL use-case integration

## Goal

Add repo-local PITFALL doctrine and retained checks for FAUNA's animal-pressure,
consumer-boundary, source-readiness, and publisher-boundary failure modes.

## Change

- Added `.pitfall/PITFALL.md`.
- Added principles, invariants, and pitfalls for proof-depth validation,
  living-pressure records, consumer ownership, capability expansion, and
  publisher contracts.
- Added `tools\check-fauna-proof.ps1` so the invalid proof-depth fixture is
  expected to fail with `duplicate_species_id`.
- Added `crates/fauna-core/tests/pitfall_policy.rs` for the two open use-case risks:
  `FAUNA-PF-03` and `FAUNA-PF-04`.

## Research Accounting

`FAUNA-PF-01` is a PITFALL-led fix because it turned a manual proof-depth
negative fixture into a rerunnable script. `FAUNA-PF-03` and `FAUNA-PF-04`
remain open doctrine risks with retained tests; file a GitHub issue only if a
future public release or downstream adoption plan needs scheduled follow-up.

## Validation

```powershell
C:\Users\giodl\.cargo\bin\cargo.exe fmt --check
C:\Users\giodl\.cargo\bin\cargo.exe test
C:\Users\giodl\.cargo\bin\cargo.exe test -p fauna-core --test pitfall_policy
C:\Users\giodl\.cargo\bin\cargo.exe run -p fauna-cli -- validate fixtures\seed-fauna.json
C:\Users\giodl\.cargo\bin\cargo.exe run -p fauna-cli -- validate fixtures\consumers\banish-nature-rite-gamepack.json
C:\Users\giodl\.cargo\bin\cargo.exe run -p fauna-cli -- validate fixtures\consumers\banish-panel-loop-gamepack.json
pwsh -NoProfile -File tools\check-fauna-proof.ps1
C:\Users\giodl\.cargo\bin\cargo.exe run --manifest-path C:\src\TRACKER\repos\standards-protocols\pitfall\Cargo.toml -q -p pitfall-cli -- C:\src\TRACKER\repos\knowledge-systems\fauna --format json
python C:\src\TRACKER\repos\standards-protocols\pitfall\tools\check_pitfall.py C:\src\TRACKER\repos\knowledge-systems\fauna
git diff --check
```
