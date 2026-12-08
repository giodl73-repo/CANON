# Pulse 05: PITFALL adoption

## Goal

Add repo-local PITFALL doctrine for GENES so kinship, inheritance, succession,
consumer-boundary, publisher-boundary, and source-custody risks are durable.

## Change

- Added `.pitfall/PITFALL.md`.
- Added 5 principles in `.pitfall/PRINCIPLES.md`.
- Added 5 invariants in `.pitfall/INVARIANTS.md`.
- Added 5 pitfalls in `.pitfall/PITFALLS.md`.

## Findings

- `GENES-PF-01`, `GENES-PF-02`, `GENES-PF-03`, and `GENES-PF-04` remain open
  repo-local risks.
- `GENES-PF-05` is mitigated by the product plan and wave posture that defer
  RLINE/SLICE extraction, GEDCOM/import-export, runtime simulation, and shared
  query kernels until repeated consumer proof exists.
- No GitHub issue was filed because the current risks are structural and
  repo-local. File one only if a release, customer workflow, or cross-owner
  schedule needs public tracking.

## Validation

```powershell
C:\Users\giodl\.cargo\bin\cargo.exe run --manifest-path C:\src\TRACKER\repos\standards-protocols\pitfall\Cargo.toml -q -p pitfall-cli -- validate C:\src\TRACKER\repos\knowledge-systems\genes --format json
python C:\src\TRACKER\repos\standards-protocols\pitfall\tools\check_pitfall.py C:\src\TRACKER\repos\knowledge-systems\genes
C:\Users\giodl\.cargo\bin\cargo.exe fmt --check
C:\Users\giodl\.cargo\bin\cargo.exe test
C:\Users\giodl\.cargo\bin\cargo.exe run -p genes-cli -- validate fixtures\seed-genes.json
C:\Users\giodl\.cargo\bin\cargo.exe run -p genes-cli -- validate fixtures\bad-genes.json
git diff --check
```

The invalid fixture command is expected to fail with structured errors such as
`unknown_subject_ref` and `unknown_claim_system`.

`fletch registry validate --file .fletch\registries\genes-foundation-assets.json`
was attempted but not completed because `fletch` is not available on PATH in
this environment.
