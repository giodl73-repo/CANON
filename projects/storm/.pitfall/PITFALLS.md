# STORM Pitfalls

## STORM-PF-01: Scenario Weather Becomes Emergency Advice

**Pattern:** A weather, hazard, preparedness, or recovery record is read as
real-world emergency guidance, forecast certainty, climate prediction, or safety
instruction.

**Actor:** Scenario author, public summary author, publisher user, customer
reader, downstream maintainer, or future agent reusing STORM records.

**Task:** Publish, summarize, package, or apply a STORM weather, hazard,
preparedness, or recovery record.

**Surface:** README examples, scenario packs, preparedness profiles, recovery
windows, public summaries, publisher registries, and generated artifacts.

**Likely mistake:** Treat a product-neutral scenario record as emergency
guidance, forecast certainty, climate prediction, safety instruction, or
customer-ready advice because the hazard language is concrete.

**Consequence:** STORM can imply real-world safety authority or public
emergency readiness it explicitly does not own.

**Owner:** STORM owns scenario pressure and evidence labels; emergency
authorities, downstream products, and publication reviewers own real-world
advice, safety claims, and customer-use approval.

**Domain:** README examples, scenario packs, preparedness profiles, recovery
windows, public summaries, and publisher outputs.

**Detection difficulty:** High-consequence weather language needs concrete
signals and actions, so it can accidentally sound prescriptive.

**Structural solution:** Keep non-goals, evidence limits, synthetic/source
posture, and downstream ownership visible before publication or customer use.
`docs/storm-claim-boundaries.v1.json` now records allowed scenario uses,
blocked emergency-advice claims, required publication fields, and Evidence
Custodian ownership in machine-readable form.

**Evidence:** `README.md`, `PRODUCT_PLAN.md`, `.roles/ROLE.md`, and
`docs/scenario-expansion.md`, and `docs/storm-claim-boundaries.v1.json`.

**Test:** `crates/storm-core/tests/pitfall_policy.rs` parses the boundary
manifest and asserts that STORM weather, hazard, preparedness, and recovery
records cannot claim real-world emergency guidance, forecast certainty, climate
prediction, safety instruction, customer-ready emergency advice, or
public-safety authority.

**Status:** MITIGATED

## STORM-PF-02: Hazard Handoff Becomes Downstream Damage Model

**Pattern:** STORM consequence or affected-system text starts deciding PORTO
route effects, CERES costs, FAUNA/FLORA ecology, RITE legitimacy, BANISH
mechanics, CANON identity, LUCIA interpretation, or TRACKER policy.

**Actor:** Hazard fixture author, consumer-probe author, downstream maintainer,
portfolio dependency reviewer, or future agent expanding affected-system text.

**Task:** Add or reuse a hazard event, affected-system handoff, consumer
fixture, scenario expansion row, or portfolio dependency report.

**Surface:** Hazard events, affected-system handoffs, consumer fixtures,
scenario expansion tables, quality rubric, and portfolio dependency reports.

**Likely mistake:** Let a bounded weather-pressure handoff decide downstream
map, economy, ecology, ritual, game, identity, narrative, or portfolio behavior.

**Consequence:** Consumer-owned domain behavior moves into STORM and creates
implicit adoption obligations for sibling repos.

**Owner:** STORM owns bounded pressure and handoff labels; PORTO, CERES, FAUNA,
FLORA, RITE, BANISH, CANON, LUCIA, and TRACKER own their respective decisions.

**Domain:** Hazard events, affected-system handoffs, consumer fixtures,
scenario expansion, and portfolio dependency reports.

**Detection difficulty:** Handoff text must be concrete enough to be useful, so
it can quietly absorb consumer-owned behavior.

**Structural solution:** Keep STORM consequences as bounded pressure and require
consumer-owned acceptance for map, economy, ecology, ritual, game, identity,
narrative, or portfolio effects. `docs/storm-claim-boundaries.v1.json` now
records source layer, allowed support, blocked downstream-model claims, required
handoff fields, and Consumer Boundary Skeptic ownership in machine-readable
form.

**Evidence:** `.roles/parliament/consumer-boundary-skeptic.md`,
`docs/scenario-expansion.md`, `QUALITY_RUBRIC.md`, `fixtures/seed-storm.json`,
and `docs/storm-claim-boundaries.v1.json`.

**Test:** `crates/storm-core/tests/pitfall_policy.rs` parses the boundary
manifest and asserts that STORM handoffs cannot claim PORTO map effects, CERES
economics, FAUNA/FLORA models, RITE adjudication, BANISH mechanics, CANON
identity governance, LUCIA interpretation, or TRACKER policy.

**Status:** MITIGATED

## STORM-PF-03: Preparedness Window Becomes Universal Playbook

**Pattern:** A preparedness profile or recovery window is reused as a universal
best practice instead of a scenario-specific tradeoff with evidence limits and
downstream owners.

**Actor:** Preparedness profile author, recovery-window author, public summary
author, game-needs reviewer, downstream maintainer, or future agent extracting
reusable guidance.

**Task:** Promote, package, or reuse a preparedness profile, recovery window,
game-needs score, scenario pack, or public-facing summary.

**Surface:** Preparedness profiles, recovery windows, game-needs scoring,
scenario packs, quality rubric, and public-facing summaries.

**Likely mistake:** Convert scenario-specific tradeoffs and recovery timing
into universal best practices or imperative real-world action guidance.

**Consequence:** STORM can prescribe unsafe or unowned action guidance while
masking downstream owner decisions and evidence limits.

**Owner:** Preparedness/Recovery Reviewer owns tradeoff framing; downstream
repos and public-safety authorities own actual operational decisions.

**Domain:** Preparedness profiles, recovery windows, game-needs scoring,
scenario packs, and public-facing summaries.

**Detection difficulty:** Preparedness language is naturally action-oriented,
and useful recovery windows look like instructions unless scope is repeated.

**Structural solution:** Require target hazard, tradeoff, timing, recovery
action, downstream decision, and evidence before promotion; avoid imperative
real-world guidance. `docs/storm-claim-boundaries.v1.json` now records allowed
scenario-specific uses, blocked universal-playbook claims, required profile and
window fields, and Preparedness/Recovery Reviewer ownership in machine-readable
form.

**Evidence:** `.roles/parliament/preparedness-recovery-reviewer.md`,
`docs/game-needs-rubric.md`, `QUALITY_RUBRIC.md`,
`crates/storm-core/src/lib.rs`, and `docs/storm-claim-boundaries.v1.json`.

**Test:** `crates/storm-core/tests/pitfall_policy.rs` parses the boundary
manifest and asserts that preparedness and recovery records cannot claim
universal best practice, imperative real-world action guidance, emergency
playbook, operational safety instruction, downstream scheduling policy, or
customer-ready preparedness advice.

**Status:** MITIGATED

## STORM-PF-04: Publisher Registry Looks Like Hazard Authority

**Pattern:** A FLETCH registry row, future PEBBLE pack, CROP slice, or PROOF
report is mistaken for source certification, forecast readiness, emergency
approval, customer readiness, or downstream adoption.

**Actor:** Publisher author, FLETCH registry reader, pack consumer, evidence
custodian, customer-readiness reviewer, or future agent wiring publication.

**Task:** Register, validate, publish, fetch, package, or cite STORM assets
through FLETCH, future PEBBLE/CROP/PROOF surfaces, or user-mode configuration.

**Surface:** `.fletch/registries/storm-foundation-assets.json`, generated
reports, publisher packs, source-custody notes, validation output, and
configuration examples.

**Likely mistake:** Read registry presence, local validation, or package shape
as source certification, forecast readiness, emergency approval, customer
readiness, or downstream adoption.

**Consequence:** STORM artifacts can look official and reusable without the
source posture, custody, validation, and downstream-adoption boundaries needed
for publication.

**Owner:** Evidence Custodian owns source posture and registry metadata; STORM
maintainers own local validation state; downstream repos own adoption approval.

**Domain:** Publishing, generated artifacts, source custody, and user-mode
configuration.

**Detection difficulty:** Registered assets look official and reusable even when
their source posture is repo-owned, synthetic, provisional, or planning-only.

**Structural solution:** Published artifacts must repeat owner repo, asset kind,
fetch policy, custody status, validation state, evidence posture, and downstream
adoption boundary. The foundation FLETCH registry now carries those fields on
each row so publication metadata cannot imply forecast authority, emergency
approval, hazard certification, customer readiness, or downstream adoption.

**Evidence:** `.fletch/registries/storm-foundation-assets.json`,
`context/waves/2026-05-17-storm-foundation/pulses/pulse-04.md`, and
`.roles/stakeholders/evidence-custodian.md`.

**Test:** `crates/storm-core/tests/pitfall_policy.rs` parses every foundation
registry row and requires row-level validation state, evidence posture, and
downstream adoption boundary metadata.

**Status:** MITIGATED

## STORM-PF-05: Shared Disaster Engine Extraction Starts Too Early

**Pattern:** STORM weather, hazard, time-window, or scenario primitives are
extracted into RLINE, SLICE, or another shared engine before multiple consumers
prove the same product-neutral artifact contract.

**Domain:** Shared dependency adoption, graph/query/time primitives, runtime
disaster mechanics, climate/forecast modeling, and cross-repo architecture.

**Detection difficulty:** Weather and hazard primitives are naturally reusable,
so early extraction can look like architecture cleanup rather than premature
coupling.

**Structural solution:** Keep forecasting, climate simulation, emergency advice,
runtime disaster mechanics, and shared query/time kernels deferred until
repeated consumer fixtures and owner-reviewed migration evidence exist.

**Evidence:** `README.md`, `PRODUCT_PLAN.md`, `context/waves/PHASES.md`, and
`docs/scenario-expansion.md`.

**Status:** MITIGATED
