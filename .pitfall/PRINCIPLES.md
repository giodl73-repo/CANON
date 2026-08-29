# CANON Principles

## CANON-P-01: Identity Claims Stay Evidence-Scoped

**Status:** ACTIVE

**Statement:** CANON can say two names, records, or events refer to the same
canonical identity only within the scope supported by evidence.

**Decision rule:** Treat exact aliases, related-but-distinct aliases, merges,
splits, and deprecations as different claims with their own evidence burden.

**Evidence:** `README.md`, `PRODUCT_PLAN.md`, `.roles/ROLE.md`, and
`docs/capability-expansion.md`.

## CANON-P-02: Continuity Events Preserve Change Rather Than Erase It

**Status:** ACTIVE

**Statement:** CANON records identity and continuity changes as events with
participants, evidence, and consequences instead of silently rewriting history.

**Decision rule:** Represent merges, splits, adoptions, source backfills, schema
changes, and publications as continuity events when they change what a consumer
can rely on.

**Test:** `cargo run -p canon-cli -- validate fixtures\seed-canon.json`.

## CANON-P-03: Consumers Own Interpretation And Policy

**Status:** ACTIVE

**Statement:** CANON provides canonical identity and continuity records while
LUCIA, GENES, PORTO, CERES, RITE, MAXIM, BANISH, and TRACKER keep their local
meaning, kinship, map, economy, legitimacy, guide, game, and portfolio policy.

**Decision rule:** Consumer probes may validate identity use, but they must not
move consumer semantics into CANON.

**Evidence:** `README.md`, `PRODUCT_PLAN.md`, `.roles/ROLE.md`, and
`fixtures/consumers`.

## CANON-P-04: Validation Keeps Uncertainty Visible

**Status:** ACTIVE

**Statement:** Deterministic validation should catch missing identities,
collisions, empty fields, and unsupported evidence without pretending uncertain
identity questions are settled.

**Decision rule:** Use warnings or explicit related-but-distinct claims for
weak evidence instead of collapsing uncertainty into a canonical assertion.

**Test:** `cargo run -p canon-cli -- validate fixtures\fail-unknown-participant.json`.

## CANON-P-05: Publisher Systems Carry Canon Artifacts, Not Canon Authority

**Status:** ACTIVE

**Statement:** PROOF, CROP, PEBBLE, and FLETCH may validate, slice, package, or
publish canon artifacts, but they do not decide identity equivalence,
continuity truth, or downstream adoption.

**Decision rule:** Generated or registered artifacts must name owner repo,
asset kind, source evidence, and consumer boundary.

**Evidence:** `.fletch/registries/canon-foundation-assets.json` and
`context/waves/2026-05-17-canon-foundation/pulses/pulse-05.md`.
