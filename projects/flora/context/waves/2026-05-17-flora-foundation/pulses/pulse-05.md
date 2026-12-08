# Pulse 05: FLETCH registry seed

## Goal

Publish the first FLORA-owned FLETCH registry for stable plant-life fixtures,
consumer probes, rubric, and capability-map assets.

## Change

- Added `.fletch\registries\flora-foundation-assets.json`.
- Registered the seed fixture, BANISH nature-rite probe, quality rubric, and
  capability expansion document as repo-owned local file assets.

## Validation

```powershell
cargo fmt --check
cargo test
cargo run -p flora-cli -- validate fixtures\seed-flora.json
fletch registry validate --file .fletch\registries\flora-foundation-assets.json
```
