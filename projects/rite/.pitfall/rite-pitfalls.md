# RITE Pitfalls

## RITE-PF-01: Expected-Failure Fixture Is Listed But Not Asserted

**Status:** MITIGATED

**Pattern:** README validation lists the duplicate-rite fixture as a raw command without a single retained proof that requires it to fail with the expected finding.

**Domain:** README validation, fixture proof, CLI validation, and future generated proof docs.

**Detection difficulty:** The duplicate fixture exits 1 correctly when run by hand, but a command list can be misread as all commands should succeed.

**Structural solution:** Keep a retained proof command that accepts the seed fixture, rejects the duplicate fixture, and checks for `duplicate_rite_id`.

**Evidence:** PITFALL adoption added `tools\check-rite-proof.ps1` and updated `README.md`.

## RITE-PF-02: Ritual Evidence Becomes Theological Or Legal Authority

**Status:** MITIGATED

**Pattern:** RITE records, role reviews, or public summaries are presented as real-world religious truth, theology, law, adjudication, or cultural prescription.

**Domain:** README claims, public/customer-facing docs, downstream packs, LUCIA/MAXIM handoffs, and research excerpts.

**Detection difficulty:** Obligation and taboo language can sound normative unless evidence and validation scope are explicit.

**Structural solution:** Keep RITE framed as a product-neutral evidence/validation layer for meaning systems, with theology, law, interpretation, and prescription out of scope.

**Evidence:** `README.md`, `PRODUCT_PLAN.md`, `.roles\ROLE.md`, `QUALITY_RUBRIC.md`, `.pitfall\rite-principles.md`, `docs\authority-boundaries.v1.json`, and `crates\rite-core\tests\pitfall_policy.rs`.

**Test:** `cargo test -p rite-core --test pitfall_policy`.

## RITE-PF-03: Consumer Probe Becomes Downstream Ownership

**Status:** MITIGATED

**Pattern:** BANISH, LUCIA, CANON, PORTO, CERES, MAXIM, or future consumer fixtures are treated as if RITE owns game mechanics, cultural interpretation, identity, route geometry, economics, or reference synthesis.

**Domain:** consumer fixtures, product plans, role reviews, public pack descriptions, and cross-repo handoffs.

**Detection difficulty:** Meaning-pressure fixtures are useful precisely because they touch many sibling systems, which can make ownership boundaries blur.

**Structural solution:** Keep RITE records limited to ritual evidence, obligation, taboo, place/calendar activation, and validation while consumer repos retain adjacent semantics and release evidence.

**Evidence:** `README.md`, `PRODUCT_PLAN.md`, `QUALITY_RUBRIC.md`, `.roles\ROLE.md`, `fixtures\consumers\*.json`, `docs\authority-boundaries.v1.json`, and `crates\rite-core\tests\pitfall_policy.rs`.

**Test:** `cargo test -p rite-core --test pitfall_policy`.

## RITE-PF-04: Capability Expansion Outruns Source And Consumer Evidence

**Status:** MITIGATED

**Pattern:** The 50-100 candidate capability expansion becomes a public claim of supported ritual/meaning coverage before fixtures, source refs, and consumer fit exist.

**Domain:** `docs\agent-expansion-experiment.md`, `docs\capability-expansion.md`, future packs, generated summaries, and research paper framing.

**Detection difficulty:** A large candidate list gives an impression of coverage even when it is explicitly a proposal set.

**Structural solution:** Keep expansion language proposal-scoped until candidate systems have validated fixtures, evidence references, and consumer-fit proof.

**Evidence:** `docs\agent-expansion-experiment.md`, `docs\capability-expansion.md`, `QUALITY_RUBRIC.md`, and `PRODUCT_PLAN.md`.

## RITE-PF-05: Publisher Contract Claims Arrive Before Tool Boundaries

**Status:** MITIGATED

**Pattern:** RITE implies PROOF/CROP/PEBBLE/FLETCH/RLINE/SLICE integration before those dependency contracts are implemented, validated, or delegated.

**Domain:** README, product plan, wave docs, publisher artifacts, dependency trackers, and public/customer-facing pack claims.

**Detection difficulty:** Planned dependency names can read like shipped integration unless the status remains explicit.

**Structural solution:** Keep publisher and extraction surfaces planned/deferred until concrete artifacts and validation commands exist.

**Evidence:** `README.md`, `PRODUCT_PLAN.md`, `context\waves\PHASES.md`, and `context\waves\2026-05-17-rite-foundation\WAVE.md`.
