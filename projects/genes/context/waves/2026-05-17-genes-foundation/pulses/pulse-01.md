# Pulse 01: Workspace foundation

## Goal

Create the GENES repository foundation and first tested kinship/inheritance
contract.

## Changes

- Add Rust workspace with `genes-core` and `genes-cli`.
- Add seed fixture proving multiple inheritance systems can coexist.
- Add README, product plan, quality rubric, wave docs, and repo skills.
- Add TRACKER dependency intake and portfolio records.

## Validation

- `cargo fmt --check`
- `cargo test`
- `cargo run -p genes-cli -- validate fixtures\seed-genes.json`
- `git grep -n "GENES" -- README.md PRODUCT_PLAN.md context\waves\PHASES.md`
- `git diff --check`

## Status

Active.
