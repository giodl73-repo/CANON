# Pulse 05: PITFALL adoption

## Goal

Add repo-local PITFALL doctrine for STORM so weather, hazard, preparedness,
recovery, consumer-boundary, publisher-boundary, and source-custody risks are
durable.

## Change

- Added `.pitfall/PITFALL.md`.
- Added 5 principles in `.pitfall/PRINCIPLES.md`.
- Added 5 invariants in `.pitfall/INVARIANTS.md`.
- Added 5 pitfalls in `.pitfall/PITFALLS.md`.

## Findings

- `STORM-PF-01`, `STORM-PF-02`, and `STORM-PF-03` remain open repo-local risks.
- `STORM-PF-04` is mitigated by row-level FLETCH registry metadata for
  validation state, evidence posture, and downstream adoption boundary.
- `STORM-PF-05` is mitigated by the product plan and wave posture that defer
  forecasting, climate simulation, emergency advice, runtime disaster mechanics,
  and shared query/time kernels until repeated consumer proof exists.
- The second-pass use-case review added actor, task, surface, likely mistake,
  consequence, owner, and retained test coverage for `STORM-PF-01` through
  `STORM-PF-04`.
- No GitHub issue was filed because the current risks are structural and
  repo-local. File one only if a release, customer workflow, or cross-owner
  schedule needs public tracking.

## Validation

```powershell
C:\Users\giodl\.cargo\bin\cargo.exe run --manifest-path C:\src\TRACKER\repos\standards-protocols\pitfall\Cargo.toml -q -p pitfall-cli -- validate C:\src\TRACKER\repos\knowledge-systems\storm --format json
python C:\src\TRACKER\repos\standards-protocols\pitfall\tools\check_pitfall.py C:\src\TRACKER\repos\knowledge-systems\storm
C:\Users\giodl\.cargo\bin\cargo.exe fmt --check
C:\Users\giodl\.cargo\bin\cargo.exe test
C:\Users\giodl\.cargo\bin\cargo.exe test -p storm-core --test pitfall_policy
C:\Users\giodl\.cargo\bin\cargo.exe run -p storm-cli -- validate fixtures\seed-storm.json
C:\Users\giodl\.cargo\bin\cargo.exe run -p storm-cli -- validate fixtures\fail-unknown-weather-system.json
git diff --check
```

The invalid fixture command is expected to fail with `unknown_weather_system`.

`fletch registry validate --file .fletch\registries\storm-foundation-assets.json`
was attempted but not completed because `fletch` is not available on PATH in
this environment.
