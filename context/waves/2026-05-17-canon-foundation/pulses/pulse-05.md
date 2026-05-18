# Pulse 05: FLETCH registry seed

## Goal

Publish the first CANON-owned FLETCH registry so downstream repos can discover
stable identity, continuity, seed-fixture, and consumer-probe assets without
MUNDUS becoming the owner of CANON outputs.

## Change

- Added `.fletch\registries\canon-foundation-assets.json`.
- Registered README/product-plan context, the seed canon fixture, and the BANISH
  ten-gamepack consumer probe as repo-owned local file assets.

## Validation

```powershell
cargo fmt --check
cargo test
cargo run -p canon-cli -- validate fixtures\seed-canon.json
fletch registry validate --file .fletch\registries\canon-foundation-assets.json
```
