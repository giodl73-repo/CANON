# RITE Invariants

## RITE-I-01: Seed Fixture Validates Without Errors

**Status:** VERIFIED

**Invariant:** `fixtures\seed-rite.json` validates with `rite-cli` and returns no error findings.

**Why it matters:** The seed fixture is the smallest executable proof that rite, obligation, taboo, sacred-place, calendar, and evidence references fit the schema.

**Evidence:** `fixtures\seed-rite.json`, `crates\rite-core\src\lib.rs`, and `README.md`.

**Test:** `cargo run -p rite-cli -- validate fixtures\seed-rite.json`.

## RITE-I-02: Duplicate Rite IDs Are Errors

**Status:** VERIFIED

**Invariant:** Duplicate `rite_id` values produce a `duplicate_rite_id` error and a non-zero CLI exit.

**Why it matters:** Downstream packs and CANON-facing references need stable rite identity.

**Evidence:** `crates\rite-core\src\lib.rs`, `fixtures\fail-duplicate-rite.json`, and `README.md`.

**Test:** `pwsh -NoProfile -File tools\check-rite-proof.ps1`.

## RITE-I-03: Proof Fixtures Cover Accepted And Rejected Records

**Status:** VERIFIED

**Invariant:** The retained proof accepts `fixtures\seed-rite.json` and rejects `fixtures\fail-duplicate-rite.json`.

**Why it matters:** A raw command list that includes an expected-failure fixture can be copied as if all commands should pass.

**Evidence:** `README.md`, `fixtures\seed-rite.json`, `fixtures\fail-duplicate-rite.json`, and `tools\check-rite-proof.ps1`.

**Test:** `pwsh -NoProfile -File tools\check-rite-proof.ps1`.

## RITE-I-04: BANISH Consumer Probes Validate As RITE Documents

**Status:** VERIFIED

**Invariant:** BANISH nature-rite and panel-loop consumer fixtures validate through the RITE CLI without moving BANISH game rules into RITE.

**Why it matters:** Consumer probes prove immediate usefulness while preserving product boundaries.

**Evidence:** `fixtures\consumers\banish-nature-rite-gamepack.json`, `fixtures\consumers\banish-panel-loop-gamepack.json`, `README.md`, and `QUALITY_RUBRIC.md`.

**Test:** `cargo run -p rite-cli -- validate fixtures\consumers\banish-nature-rite-gamepack.json`; `cargo run -p rite-cli -- validate fixtures\consumers\banish-panel-loop-gamepack.json`.

## RITE-I-05: Planned Publisher Dependencies Stay Outside RITE

**Status:** VERIFIED

**Invariant:** PROOF, CROP, PEBBLE, FLETCH, RLINE, and SLICE remain planned/deferred dependency surfaces, not hidden RITE ownership.

**Why it matters:** RITE should not become a packaging, cropping, fetch/cache, context-selection, or timeline-kernel repo by accident.

**Evidence:** `README.md`, `PRODUCT_PLAN.md`, `context\waves\PHASES.md`, and `context\waves\2026-05-17-rite-foundation\WAVE.md`.

**Test:** `git grep -n "RITE" -- README.md PRODUCT_PLAN.md context\waves\PHASES.md`.

## RITE-I-06: Authority And Consumer Boundaries Are Testable

**Status:** VERIFIED

**Invariant:** RITE's authority boundary denies theological, legal, adjudicative, cultural-prescriptive, and historical-interpretive authority, and its consumer boundary keeps BANISH, LUCIA, CANON, PORTO, CERES, and MAXIM ownership outside RITE.

**Why it matters:** Consumer probes are useful only when validating a RITE fixture cannot be mistaken for real-world authority, downstream adoption, release approval, or ownership transfer.

**Evidence:** `docs\authority-boundaries.v1.json`, `.pitfall\rite-pitfalls.md`, `README.md`, `PRODUCT_PLAN.md`, and `.roles\ROLE.md`.

**Test:** `cargo test -p rite-core --test pitfall_policy`.
