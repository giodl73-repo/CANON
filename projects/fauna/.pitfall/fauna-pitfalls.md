# FAUNA Pitfalls

## FAUNA-PF-01: Proof-Depth Negative Fixture Is Listed But Not Asserted

**Status:** MITIGATED

**Pattern:** A proof document lists an invalid fixture command but does not provide a retained proof script that requires the command to fail with the expected finding.

**Domain:** `docs\proof-depth.md`, proof fixtures, CLI validation, and future generated proof docs.

**Detection difficulty:** Running every command by hand shows the invalid fixture exits 1, but a simple command list can be misread as all commands should succeed.

**Structural solution:** Keep a retained proof command that accepts the valid proof fixture, rejects the invalid fixture, and checks for `duplicate_species_id`.

**Evidence:** PITFALL adoption added `tools\check-fauna-proof.ps1` and updated `docs\proof-depth.md`.

## FAUNA-PF-02: Animal Pressure Collapses Back Into Flavor Text

**Status:** MITIGATED

**Pattern:** Species appear as decorative names or generic resources instead of behavior-backed pressures that change decisions.

**Domain:** seed fixtures, consumer fixtures, capability candidates, and rubric promotion.

**Detection difficulty:** Labels such as predator, pest, or livestock look meaningful until behavior, season, habitat, and downstream effect fields are checked together.

**Structural solution:** Require living-pressure, habitat-grounding, behavior-specificity, downstream-boundary, and evidence-readiness rubric checks before promotion.

**Evidence:** `QUALITY_RUBRIC.md`, `fixtures\seed-fauna.json`, `fixtures\consumers\banish-nature-rite-gamepack.json`, and `docs\capability-expansion.md`.

## FAUNA-PF-03: Consumer Probe Becomes Downstream Ownership

**Status:** MITIGATED

**Pattern:** BANISH, PORTO, CERES, LUCIA, CANON, or future consumer fixtures are treated as if FAUNA owns game mechanics, route geometry, prices, ritual interpretation, or canonical identity.

**Domain:** consumer fixtures, README claims, product plans, role reviews, and public/customer-facing pack descriptions.

**Detection difficulty:** Useful cross-repo fixtures can look like ownership transfer when the adjacent repo is not present in the review.

**Structural solution:** Keep FAUNA records limited to animal evidence, behavior, pressure, and validation while consumer repos retain adjacent semantics and release evidence.

**Evidence:** `README.md`, `PRODUCT_PLAN.md`, `QUALITY_RUBRIC.md`,
`.roles\ROLE.md`, `fixtures\consumers\*.json`,
`docs\pitfall-boundaries.v1.json`, and
`crates/fauna-core/tests/pitfall_policy.rs`.

**Test:** `crates/fauna-core/tests/pitfall_policy.rs`

## FAUNA-PF-04: Capability Expansion Outruns Source And Consumer Evidence

**Status:** MITIGATED

**Pattern:** The 50-100 candidate capability expansion becomes a public claim of supported animal-life coverage before fixtures, source refs, and at least one consumer fit exist.

**Domain:** `docs\agent-expansion-experiment.md`, `docs\capability-expansion.md`, future packs, generated summaries, and research paper framing.

**Detection difficulty:** A large candidate list gives an impression of coverage even when it is explicitly a proposal set.

**Structural solution:** Keep expansion language proposal-scoped until candidate systems have validated fixtures, evidence references, and consumer-fit proof.

**Evidence:** `docs\agent-expansion-experiment.md`,
`docs\capability-expansion.md`, `QUALITY_RUBRIC.md`, `PRODUCT_PLAN.md`,
`docs\pitfall-boundaries.v1.json`, and
`crates/fauna-core/tests/pitfall_policy.rs`.

**Test:** `crates/fauna-core/tests/pitfall_policy.rs`

## FAUNA-PF-05: Publisher Contract Claims Arrive Before Tool Boundaries

**Status:** MITIGATED

**Pattern:** FAUNA implies PROOF/CROP/PEBBLE/FLETCH/RLINE/SLICE integration before those dependency contracts are implemented, validated, or delegated.

**Domain:** README, product plan, wave docs, publisher artifacts, dependency trackers, and public/customer-facing pack claims.

**Detection difficulty:** Planned dependency names can read like shipped integration unless the status remains explicit.

**Structural solution:** Keep publisher and extraction surfaces planned/deferred until concrete artifacts and validation commands exist.

**Evidence:** `README.md`, `PRODUCT_PLAN.md`, `context\waves\PHASES.md`, and `context\waves\2026-05-17-fauna-foundation\WAVE.md`.
