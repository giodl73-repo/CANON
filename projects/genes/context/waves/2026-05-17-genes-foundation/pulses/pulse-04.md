# Pulse 04: FLETCH registry seed

## Goal

Publish the first GENES-owned FLETCH registry for stable kinship, lineage,
inheritance, rubric, and capability-map assets.

## Change

- Added `.fletch\registries\genes-foundation-assets.json`.
- Registered the seed fixture, quality rubric, and community-lineage expansion
  document as repo-owned local file assets.

## Validation

```powershell
cargo fmt --check
cargo test --quiet
cargo run -p genes-cli -- validate fixtures\seed-genes.json
fletch registry validate --file .fletch\registries\genes-foundation-assets.json
```
