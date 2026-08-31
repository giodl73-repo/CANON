# CANON Invariants

## CANON-I-01: Canonical Entity IDs Are Unique

**Status:** VERIFIED

**Invariant:** A canon document cannot contain the same `canon_id` more than
once without producing a validation error.

**Why it matters:** Stable identity is the core contract; duplicate ids destroy
alias, evidence, event, and consumer references.

**Evidence:** `crates/canon-core/src/lib.rs`.

**Test:** `cargo test duplicate_entity_ids_are_errors`.

## CANON-I-02: Continuity Participants Reference Entities

**Status:** VERIFIED

**Invariant:** Every continuity event participant must reference an entity in
the same canon document.

**Why it matters:** Events with dangling participants create false continuity
and cannot be safely consumed downstream.

**Evidence:** `README.md`, `fixtures/fail-unknown-participant.json`, and
`crates/canon-core/src/lib.rs`.

**Test:** `cargo run -p canon-cli -- validate fixtures\fail-unknown-participant.json`
returns `unknown_event_participant`.

## CANON-I-03: Entity And Event Evidence Remains Visible

**Status:** ENFORCED

**Invariant:** Canonical entities and continuity events retain evidence
references, and missing evidence is surfaced by validation.

**Why it matters:** Identity and continuity claims without source references
can be overread as authority rather than reviewable assertions.

**Enforcement:** `crates/canon-core/src/lib.rs` reports
`entity_without_evidence`, `distinct_alias_without_evidence`, and
`event_without_evidence`.

**Evidence:** `fixtures/seed-canon.json`.

## CANON-I-04: Consumer Fixtures Preserve Boundary Notes

**Status:** VERIFIED

**Invariant:** Consumer probes validate CANON identity and continuity use while
naming the downstream repo that owns non-identity semantics.

**Why it matters:** Consumer examples prove usefulness but can otherwise import
PORTO geography, CERES economics, BANISH mechanics, or LUCIA interpretation.

**Evidence:** `fixtures/consumers/banish-ash-vale.json`,
`fixtures/consumers/banish-ten-gamepack.json`, and
`fixtures/consumers/banish-panel-loop-gamepack.json`.

**Test:** `cargo run -p canon-cli -- validate fixtures\consumers\banish-ten-gamepack.json`.

## CANON-I-05: Foundation Registry Points At CANON-Owned Assets

**Status:** VERIFIED

**Invariant:** The FLETCH registry seed points at CANON-owned local files and
does not claim external publication, source certification, or consumer
adoption.

**Why it matters:** Fetchable canon artifacts should not become identity
authority or downstream readiness by accident.

**Evidence:** `.fletch/registries/canon-foundation-assets.json` and
`context/waves/2026-05-17-canon-foundation/pulses/pulse-05.md`.

**Test:** `fletch registry validate --file .fletch\registries\canon-foundation-assets.json`.

## CANON-I-06: Pitfall Boundaries Stay Machine-Readable

**Status:** VERIFIED

**Invariant:** Alias scope, continuity consequence ownership, and consumer probe
limits are recorded in `docs/pitfall-boundaries.v1.json` with CANON as owner and
downstream repositories as owners of interpretation and adoption approval.

**Why it matters:** Identity evidence, descriptive continuity, and passing
consumer fixtures are useful only while reviewers can distinguish them from
unsupported merges, downstream policy, or dependency adoption contracts.

**Evidence:** `docs/pitfall-boundaries.v1.json` and
`crates/canon-cli/tests/pitfall_policy.rs`.

**Test:** `cargo test -p canon-cli --test pitfall_policy`.
