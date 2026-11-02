# Pulse 07: PITFALL use-case integration

## Result

Added use-case-first fields for CANON's four open identity, continuity,
consumer-probe, and publisher-registry pitfalls, and added retained policy-test
coverage for the remaining untested publisher authority risk.

## Covered pitfalls

- `CANON-PF-01` keeps alias evidence from becoming unsupported exact identity.
- `CANON-PF-02` keeps continuity consequences descriptive rather than
  downstream interpretation or policy.
- `CANON-PF-03` keeps consumer probes bounded and separate from adoption
  contracts.
- `CANON-PF-04` keeps FLETCH registry rows and future generated artifacts from
  becoming identity truth, source certification, customer readiness, or
  downstream approval.

## Validation

```powershell
cargo fmt --check
cargo test -p canon-cli --test pitfall_policy
cargo test
cargo run -p canon-cli -- validate fixtures\seed-canon.json
cargo run -p canon-cli -- validate fixtures\fail-unknown-participant.json
```
