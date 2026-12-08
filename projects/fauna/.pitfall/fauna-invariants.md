# FAUNA Invariants

## FAUNA-I-01: Seed Fixture Validates Without Errors

**Status:** VERIFIED

**Invariant:** `fixtures\seed-fauna.json` validates with `fauna-cli` and returns no error findings.

**Why it matters:** The seed fixture is the smallest executable proof that species, habitat, behavior, pressure, and evidence references fit the schema.

**Evidence:** `fixtures\seed-fauna.json`, `crates\fauna-core\src\lib.rs`, and `README.md`.

**Test:** `cargo run -p fauna-cli -- validate fixtures\seed-fauna.json`.

## FAUNA-I-02: Duplicate Species IDs Are Errors

**Status:** VERIFIED

**Invariant:** Duplicate `species_id` values produce a `duplicate_species_id` error and a non-zero CLI exit.

**Why it matters:** Downstream packs and CANON-facing references need stable species identity.

**Evidence:** `crates\fauna-core\src\lib.rs`, `fixtures\proof\proof-depth-fauna-invalid.json`, and `docs\proof-depth.md`.

**Test:** `pwsh -NoProfile -File tools\check-fauna-proof.ps1`.

## FAUNA-I-03: Proof Fixtures Cover Accepted And Rejected Records

**Status:** VERIFIED

**Invariant:** The retained proof accepts `fixtures\proof\proof-depth-fauna.json` and rejects `fixtures\proof\proof-depth-fauna-invalid.json`.

**Why it matters:** A proof document that lists an invalid fixture without asserting failure can hide validator regressions.

**Evidence:** `docs\proof-depth.md`, `fixtures\proof\proof-depth-fauna.json`, `fixtures\proof\proof-depth-fauna-invalid.json`, and `tools\check-fauna-proof.ps1`.

**Test:** `pwsh -NoProfile -File tools\check-fauna-proof.ps1`.

## FAUNA-I-04: BANISH Consumer Probes Validate As FAUNA Documents

**Status:** VERIFIED

**Invariant:** BANISH nature-rite and panel-loop consumer fixtures validate through the FAUNA CLI without moving BANISH game rules into FAUNA.

**Why it matters:** Consumer probes prove immediate usefulness while preserving product boundaries.

**Evidence:** `fixtures\consumers\banish-nature-rite-gamepack.json`, `fixtures\consumers\banish-panel-loop-gamepack.json`, `README.md`, and `QUALITY_RUBRIC.md`.

**Test:** `cargo run -p fauna-cli -- validate fixtures\consumers\banish-nature-rite-gamepack.json`; `cargo run -p fauna-cli -- validate fixtures\consumers\banish-panel-loop-gamepack.json`.

## FAUNA-I-06: Capability Expansion Remains Proposal-Scoped

**Status:** VERIFIED

**Invariant:** Candidate capability lists cannot be promoted as supported
animal-life coverage until each promoted capability has validated fixtures,
evidence references, consumer-fit proof, and rubric review.

**Why it matters:** A large candidate list can create a public-readiness or
adoption impression before FAUNA has source and consumer evidence.

**Evidence:** `docs\agent-expansion-experiment.md`,
`docs\capability-expansion.md`, `docs\pitfall-boundaries.v1.json`, and
`crates/fauna-core/tests/pitfall_policy.rs`.

**Test:** `cargo test -p fauna-core --test pitfall_policy`.

## FAUNA-I-05: Planned Publisher Dependencies Stay Outside FAUNA

**Status:** VERIFIED

**Invariant:** PROOF, CROP, PEBBLE, FLETCH, RLINE, and SLICE remain planned/deferred dependency surfaces, not hidden FAUNA ownership.

**Why it matters:** FAUNA should not become a packaging, cropping, fetch/cache, context-selection, or timeline-kernel repo by accident.

**Evidence:** `README.md`, `PRODUCT_PLAN.md`, `context\waves\PHASES.md`, and `context\waves\2026-05-17-fauna-foundation\WAVE.md`.

**Test:** `git grep -n "FAUNA" -- README.md PRODUCT_PLAN.md context\waves\PHASES.md`.
