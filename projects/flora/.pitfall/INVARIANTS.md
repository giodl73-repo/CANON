# FLORA Invariants

## FLORA-I-01: Plant IDs Are Unique

**Status:** VERIFIED

**Invariant:** A FLORA document cannot contain the same `plant_id` more than
once without producing a validation error.

**Why it matters:** Stable plant identity is the base contract for habitat,
cycle, use/threat, evidence, consumer fixture, and publisher references.

**Evidence:** `crates/flora-core/src/lib.rs` and
`fixtures/proof-depth/failure-flora.json`.

**Test:** `cargo test duplicate_plant_ids_are_errors`.

## FLORA-I-02: Promoted Plants Carry Habitat, Cycle, And Use Or Threat

**Status:** ENFORCED

**Invariant:** A plant record without habitat constraints, growth cycles, or
use/threat records produces validation warnings.

**Why it matters:** Plant-life records lose FLORA's purpose when they become
names without growth pressure, place constraints, or downstream relevance.

**Evidence:** `crates/flora-core/src/lib.rs`, `QUALITY_RUBRIC.md`, and
`fixtures/seed-flora.json`.

**Enforcement:** `validate_document` emits `plant_without_habitat`,
`plant_without_cycle`, and `plant_without_use_or_threat`.

## FLORA-I-03: Plant Evidence Gaps Stay Visible

**Status:** ENFORCED

**Invariant:** A plant record without evidence references produces a validation
warning instead of silently becoming source-backed.

**Why it matters:** Plant, habitat, use, medicine, blight, and regeneration
claims are easy to overstate across regions, seasons, sources, and consumer
contexts.

**Evidence:** `crates/flora-core/src/lib.rs`,
`.roles/stakeholders/evidence-custodian.md`, and `QUALITY_RUBRIC.md`.

**Enforcement:** `validate_document` emits `plant_without_evidence`.

## FLORA-I-04: Consumer Fixtures Remain Product-Neutral

**Status:** VERIFIED

**Invariant:** BANISH-oriented FLORA fixtures expose plant pressure through
habitat, cycle, use/threat, and evidence records while leaving gameplay,
ritual, route, economy, and identity decisions outside FLORA.

**Why it matters:** Consumer probes are useful only if they prove portable plant
records rather than importing sibling repo policy.

**Evidence:** `fixtures/consumers/banish-nature-rite-gamepack.json`,
`fixtures/consumers/banish-panel-loop-gamepack.json`, and
`.roles/stakeholders/consumer-adapter.md`.

**Test:** `cargo run -p flora-cli -- validate fixtures\consumers\banish-nature-rite-gamepack.json`
and `cargo run -p flora-cli -- validate fixtures\consumers\banish-panel-loop-gamepack.json`.

## FLORA-I-05: Runtime Extraction Remains Deferred

**Status:** VERIFIED

**Invariant:** FLORA does not extract a shared runtime simulator or RLINE/SLICE
ecology primitive until at least two downstream repos prove the same
product-neutral need.

**Why it matters:** Plant systems are naturally reusable, but premature
extraction would turn local plant evidence into shared engine policy.

**Evidence:** `README.md`, `PRODUCT_PLAN.md`, `context/waves/PHASES.md`, and
`docs/capability-expansion.md`.

**Test:** `git grep -n "No shared RLINE extraction\|Defer simulation/runtime extraction" -- README.md PRODUCT_PLAN.md context\waves\PHASES.md`.

## FLORA-I-06: Pitfall Boundaries Stay Machine-Readable

**Status:** VERIFIED

**Invariant:** Generic-yield promotion, consumer-outcome ownership, and
capability-expansion limits are recorded in `docs/pitfall-boundaries.v1.json`
with FLORA as plant-evidence owner and downstream repos as outcome owners.

**Why it matters:** Plant-life records are most useful when they name pressure,
but that same usefulness can make yield labels, downstream-effect text, or
capability maps look like broader authority than FLORA owns.

**Evidence:** `docs/pitfall-boundaries.v1.json` and
`crates/flora-cli/tests/pitfall_policy.rs`.

**Test:** `cargo test -p flora-cli --test pitfall_policy`.
