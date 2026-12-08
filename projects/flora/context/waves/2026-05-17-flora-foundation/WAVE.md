# FLORA Foundation Wave

## Goal

Create the first durable FLORA scaffold: repository, Rust validation core, seed
fixture, repo-local skills, and TRACKER dependency placement.

## Scope

- Plant, habitat, growth, succession, use/threat, and evidence primitives.
- CLI fixture validation.
- First BANISH/CERES/PORTO/LUCIA/CANON boundary statements.
- Planned publisher boundaries for PROOF, CROP, PEBBLE, and FLETCH.

## Non-goals

- No full plant, forest, or farming simulator.
- No downstream game mechanics, map geometry, economic prices, or cultural
  interpretation.
- No RLINE extraction until repeated consumer needs are proven.

## Pulses

| Pulse | Title | Validation |
|---:|---|---|
| 1 | Repo foundation and intake | `cargo fmt --check`; `cargo test`; `cargo run -p flora-cli -- validate fixtures\seed-flora.json` |
| 2 | Plant and habitat schema | Add fixtures that prove evidence-backed growth constraints. |
| 3 | Growth and succession schema | Add fixtures that prove cycle, regeneration, blight, use, and threat pressure. |
| 4 | Consumer probes | Validate BANISH, CERES, PORTO, LUCIA, and CANON fixture slices. |
| 5 | Publisher contract | First FLETCH local registry seed; CROP, PEBBLE, and PROOF boundaries remain planned. Validate with `fletch registry validate --file .fletch\registries\flora-foundation-assets.json`. |
| 6 | Proof-depth CLI check | Validate the accepted and duplicate-ID fixtures documented in `pulses\pulse-06.md`. |
