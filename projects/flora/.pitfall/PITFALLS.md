# FLORA Pitfalls

## FLORA-PF-01: Plant Record Becomes Generic Yield

**Pattern:** A plant, crop, orchard, woodland, herb, fiber, fuel, medicine, or
invasive record is reduced to a resource output and loses habitat, cycle,
succession, blight, regeneration, or evidence pressure.

**Domain:** Plant schemas, seed fixtures, capability expansion, consumer probes,
and README examples.

**Actor:** A game, map, culture, or economy repo maintainer selecting a FLORA
plant record for downstream use.

**Task:** Promote or reuse a plant fixture while preserving why the plant
matters.

**Surface:** `fixtures/seed-flora.json`, consumer fixture slices,
`QUALITY_RUBRIC.md`, and the `flora-core` validator.

**Likely mistake:** The maintainer keeps only the compact resource/yield label
and drops habitat, cycle, succession, blight, regeneration, or evidence fields.

**Consequence:** Downstream users get a generic resource output instead of a
plant-life pressure that changes timing, habitat, or recovery decisions.

**Owner:** FLORA owns plant evidence and lifecycle pressure; consumer repos own
their game, economy, map, culture, or identity semantics.

**Detection difficulty:** Yield language is compact and consumer-friendly, so
the loss of lifecycle state appears as simplification until a scenario needs
timing, habitat, or regeneration debt.

**Structural solution:** Require habitat, cycle, use/threat, downstream effect,
evidence fields, and explicit boundary evidence before promotion, and apply the
quality rubric to every consumer-facing fixture.

**Test:** `cargo test -p flora-cli --test pitfall_policy` parses
`docs/pitfall-boundaries.v1.json` and verifies the promotion evidence and
blocked generic-yield claims.

**Evidence:** `docs/pitfall-boundaries.v1.json`, `README.md`, `QUALITY_RUBRIC.md`,
`.roles/parliament/plant-steward.md`, and `fixtures/seed-flora.json`.

**Status:** MITIGATED

## FLORA-PF-02: Plant Pressure Becomes Consumer-Owned Outcome

**Pattern:** FLORA downstream-effect text starts deciding BANISH mechanics,
CERES price or production math, PORTO geography, LUCIA interpretation, CANON
identity, RITE legitimacy, or TRACKER policy.

**Domain:** Consumer fixtures, use/threat records, downstream effects,
capability expansion, and portfolio dependency reports.

**Actor:** A downstream consumer maintainer using FLORA pressure text in BANISH,
CERES, PORTO, LUCIA, CANON, RITE, or TRACKER.

**Task:** Convert plant evidence into a bounded consumer fixture or handoff.

**Surface:** `fixtures/consumers`, `QUALITY_RUBRIC.md`, `PRODUCT_PLAN.md`, and
dependency reports.

**Likely mistake:** The maintainer treats FLORA downstream-effect text as the
consumer repo's rule, price, route, interpretation, identity, legitimacy, or
portfolio decision.

**Consequence:** FLORA absorbs consumer-owned policy and makes a fixture look
like adoption, approval, or domain truth.

**Owner:** FLORA owns product-neutral plant pressure; each downstream repo owns
its domain-specific acceptance and release decision.

**Detection difficulty:** Plant pressure is only useful when it names a
consequence, so handoff text can quietly absorb consumer-owned behavior.

**Structural solution:** Keep FLORA records product-neutral and require
consumer-owned acceptance for game rules, economics, route geometry, cultural
meaning, identity, legitimacy, adoption, or portfolio decisions.

**Test:** `cargo test -p flora-cli --test pitfall_policy` parses
`docs/pitfall-boundaries.v1.json` and verifies that plant pressure does not
authorize consumer-owned outcomes.

**Evidence:** `docs/pitfall-boundaries.v1.json`,
`.roles/parliament/boundary-skeptic.md`,
`.roles/stakeholders/consumer-adapter.md`, `PRODUCT_PLAN.md`, and
`fixtures/consumers/banish-panel-loop-gamepack.json`.

**Status:** MITIGATED

## FLORA-PF-03: Capability Expansion Becomes Botany Or Farming Simulator

**Pattern:** The 50-100 capability expansion pulls FLORA toward a full botany,
forest, farming, medicine, disease, or ecology simulator instead of retaining
bounded plant evidence artifacts.

**Domain:** Agent expansion, capability maps, rubric revisions, future runtime
planning, and cross-repo architecture.

**Actor:** A future agent or maintainer expanding FLORA capabilities after
finding adjacent plant-life gaps.

**Task:** Decide which capabilities belong in FLORA versus a downstream or
shared runtime repo.

**Surface:** `docs/capability-expansion.md`,
`docs/agent-expansion-experiment.md`, `PRODUCT_PLAN.md`, and role review.

**Likely mistake:** The maintainer treats adjacent real gaps as permission to
build a full botany, farming, disease, medicine, or ecology simulator.

**Consequence:** FLORA becomes an unbounded runtime instead of a reusable
plant-evidence artifact repo that downstream systems can interpret safely.

**Owner:** FLORA owns bounded plant evidence and capability maps; runtime,
simulation, and consumer semantics stay with the owning downstream repos until
repeated product-neutral need exists.

**Detection difficulty:** Many plant-life gaps are real and adjacent to each
other, so repeated additions can look like completeness rather than scope creep.

**Structural solution:** Promote only repeated rubric gaps, defer runtime
simulation, and keep CERES, PORTO, BANISH, LUCIA, CANON, RITE, PROOF, CROP,
PEBBLE, FLETCH, RLINE, and SLICE ownership visible.

**Test:** `cargo test -p flora-cli --test pitfall_policy` parses
`docs/pitfall-boundaries.v1.json` while checking the capability-expansion,
agent-expansion, product-plan, and role wording that keeps FLORA bounded to
plant-evidence artifacts instead of a full botany, farming, disease, medicine,
forest, or ecology simulator.

**Evidence:** `docs/pitfall-boundaries.v1.json`,
`docs/agent-expansion-experiment.md`,
`docs/capability-expansion.md`, `PRODUCT_PLAN.md`, and
`.roles/parliament/boundary-skeptic.md`.

**Status:** MITIGATED

## FLORA-PF-04: Publisher Registry Looks Like Plant Authority

**Pattern:** A FLETCH registry row, future PEBBLE pack, CROP slice, or PROOF
report is mistaken for botany certification, medicine guidance, farming
readiness, ecological simulation, customer readiness, or downstream adoption.

**Domain:** Publishing, generated artifacts, source custody, and user-mode
configuration.

**Actor:** A public reader, publisher, or downstream maintainer using a FLORA
registry row, generated pack, slice, or report.

**Task:** Locate a FLORA artifact and decide whether it is evidence, source
truth, customer-ready output, or downstream approval.

**Surface:** `.fletch/registries/flora-foundation-assets.json`, future packs,
CROP slices, PROOF reports, and publication pulses.

**Likely mistake:** The user reads a generated or registered artifact as
botany certification, medicine guidance, farming readiness, ecological
simulation, customer readiness, or downstream adoption.

**Consequence:** A provisional FLORA artifact can be overclaimed as public
authority or customer-ready guidance.

**Owner:** FLORA owns artifact labels and evidence posture; publisher systems
own transport/report generation; downstream repos own adoption.

**Detection difficulty:** Registered assets look official and reusable even when
their source posture is repo-owned, synthetic, provisional, or planning-only.

**Structural solution:** Published artifacts must repeat owner repo, asset kind,
fetch policy, custody status, validation state, evidence posture, artifact
authority, source truth, and downstream adoption boundary.

**Test:** `crates/flora-cli/tests/pitfall_policy.rs` cites `FLORA-PF-04` while
checking the FLETCH registry metadata, evidence-custodian role, proof-depth
pulse, and README/product-plan publication boundaries that prevent generated
artifacts from becoming plant authority or downstream adoption approval.

**Evidence:** `.fletch/registries/flora-foundation-assets.json`,
`crates/flora-cli/tests/pitfall_policy.rs`,
`context/waves/2026-05-17-flora-foundation/pulses/pulse-06.md`, and
`.roles/stakeholders/evidence-custodian.md`.

**Status:** MITIGATED

## FLORA-PF-05: Shared Ecology Extraction Starts Before Repeated Need

**Pattern:** FLORA plant, habitat, growth, succession, or use/threat primitives
are extracted into RLINE, SLICE, or another shared runtime before multiple
consumers prove the same product-neutral artifact contract.

**Domain:** Shared dependency adoption, ecology/timeline primitives, runtime
simulation, and cross-repo architecture.

**Detection difficulty:** Plant systems are naturally reusable, so early
extraction can look like architectural cleanup rather than premature coupling.

**Structural solution:** Keep simulation/runtime extraction deferred until at
least two downstream repos prove the same product-neutral need and owner review
records the migration contract.

**Evidence:** `README.md`, `PRODUCT_PLAN.md`, `context/waves/PHASES.md`, and
`docs/capability-expansion.md`.

**Status:** MITIGATED
