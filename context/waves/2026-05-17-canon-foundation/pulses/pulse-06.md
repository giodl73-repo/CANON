# Pulse 06: PITFALL adoption

## Goal

Add a repo-local PITFALL doctrine layer so CANON's identity, alias, continuity,
evidence, consumer-boundary, publisher, and extraction risks are visible to
portfolio tooling.

## Change

- Added `.pitfall/PITFALL.md` as the local doctrine index.
- Added `.pitfall/PRINCIPLES.md` with five CANON decision principles.
- Added `.pitfall/INVARIANTS.md` with five identity, event, evidence,
  consumer-fixture, and registry invariants.
- Added `.pitfall/PITFALLS.md` with five recurring failure patterns.

## Findings

PITFALL adoption confirmed one existing mitigation:

- `CANON-PF-05`: RLINE extraction remains deferred until repeated downstream
  need and migration evidence exist.

PITFALL adoption surfaced four open repo-local issues:

- `CANON-PF-01`: alias evidence can become an unsupported identity merge.
- `CANON-PF-02`: continuity events can become downstream interpretation or
  policy.
- `CANON-PF-03`: consumer probes can be mistaken for adoption contracts.
- `CANON-PF-04`: publisher registry rows can look like canon authority.

## Validation

```powershell
C:\Users\giodl\.cargo\bin\cargo.exe run --manifest-path C:\src\TRACKER\repos\standards-protocols\pitfall\Cargo.toml -q -p pitfall-cli -- validate C:\src\TRACKER\repos\knowledge-systems\canon --format json
python C:\src\TRACKER\repos\standards-protocols\pitfall\tools\check_pitfall.py C:\src\TRACKER\repos\knowledge-systems\canon
C:\Users\giodl\.cargo\bin\cargo.exe fmt --check
C:\Users\giodl\.cargo\bin\cargo.exe test
C:\Users\giodl\.cargo\bin\cargo.exe run -p canon-cli -- validate fixtures\seed-canon.json
C:\Users\giodl\.cargo\bin\cargo.exe run -p canon-cli -- validate fixtures\fail-unknown-participant.json
git diff --check
```

Validation note: the `fail-unknown-participant` command is an expected-failure
proof. It returned `unknown_event_participant` for `dangling-event`.

The documented `fletch registry validate --file .fletch\registries\canon-foundation-assets.json`
command could not be rerun in this environment because `fletch` was not on PATH.
