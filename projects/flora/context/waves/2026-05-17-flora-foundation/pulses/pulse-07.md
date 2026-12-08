# Pulse 07: PITFALL adoption

## Goal

Add repo-local PITFALL doctrine for FLORA so plant, habitat, lifecycle,
consumer-boundary, publisher-boundary, and extraction risks are durable.

## Change

- Added `.pitfall/PITFALL.md`.
- Added 5 principles in `.pitfall/PRINCIPLES.md`.
- Added 5 invariants in `.pitfall/INVARIANTS.md`.
- Added 5 pitfalls in `.pitfall/PITFALLS.md`.

## Findings

- `FLORA-PF-01`, `FLORA-PF-02`, `FLORA-PF-03`, and `FLORA-PF-04` remain open
  repo-local risks.
- `FLORA-PF-05` is mitigated by the README/product-plan posture that defers
  simulation/runtime extraction and shared RLINE/SLICE primitives until at
  least two consumers prove the same product-neutral need.
- No GitHub issue was filed because the current risks are structural and
  repo-local. File one only if a release, customer workflow, or cross-owner
  schedule needs public tracking.

## Validation

```powershell
C:\Users\giodl\.cargo\bin\cargo.exe run --manifest-path C:\src\TRACKER\repos\standards-protocols\pitfall\Cargo.toml -q -p pitfall-cli -- validate C:\src\TRACKER\repos\knowledge-systems\flora --format json
python C:\src\TRACKER\repos\standards-protocols\pitfall\tools\check_pitfall.py C:\src\TRACKER\repos\knowledge-systems\flora
C:\Users\giodl\.cargo\bin\cargo.exe fmt --check
C:\Users\giodl\.cargo\bin\cargo.exe test
C:\Users\giodl\.cargo\bin\cargo.exe run -p flora-cli -- validate fixtures\seed-flora.json
C:\Users\giodl\.cargo\bin\cargo.exe run -p flora-cli -- validate fixtures\consumers\banish-nature-rite-gamepack.json
C:\Users\giodl\.cargo\bin\cargo.exe run -p flora-cli -- validate fixtures\consumers\banish-panel-loop-gamepack.json
C:\Users\giodl\.cargo\bin\cargo.exe run -p flora-cli -- validate fixtures\proof-depth\failure-flora.json
git diff --check
```

The proof-depth failure fixture command is expected to fail with
`duplicate_plant_id`.

`fletch registry validate --file .fletch\registries\flora-foundation-assets.json`
was attempted but not completed because `fletch` is not available on PATH in
this environment.
