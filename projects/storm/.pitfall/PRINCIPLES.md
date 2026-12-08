# STORM Principles

## STORM-P-01: Weather Is Pressure, Not Forecast Authority

**Status:** ACTIVE

**Statement:** STORM records product-neutral weather systems, signals, timing,
hazards, and recovery pressure without claiming real-world forecast accuracy or
emergency authority.

**Decision rule:** Reject any artifact or summary that could be read as
real-world emergency, weather, or climate advice.

**Evidence:** `README.md`, `PRODUCT_PLAN.md`,
`.roles/parliament/weather-systems-steward.md`, and `QUALITY_RUBRIC.md`.

## STORM-P-02: Hazard, Exposure, And Consequence Stay Separate

**Status:** ACTIVE

**Statement:** A weather system may create a hazard event, but exposure,
consequence, affected system, preparedness, and recovery remain separate fields.

**Decision rule:** Require promoted hazards to name the weather system,
exposure, consequence, downstream handoff, and evidence instead of collapsing
weather into damage.

**Evidence:** `crates/storm-core/src/lib.rs`,
`.roles/parliament/hazard-exposure-analyst.md`, and `fixtures/seed-storm.json`.

## STORM-P-03: Preparedness Creates Tradeoffs, Not Instructions

**Status:** ACTIVE

**Statement:** Preparedness and recovery records describe scenario pressure and
handoff timing; they do not instruct real people what to do in an emergency.

**Decision rule:** Keep costs, limits, evidence, and downstream owner visible
whenever a preparedness or recovery window is promoted.

**Evidence:** `.roles/parliament/preparedness-recovery-reviewer.md`,
`QUALITY_RUBRIC.md`, and `docs/game-needs-rubric.md`.

## STORM-P-04: Downstream Owners Decide Effects

**Status:** ACTIVE

**Statement:** STORM hands off bounded hazard pressure while PORTO, CERES,
FAUNA, FLORA, RITE, BANISH, CANON, LUCIA, and TRACKER own their respective map,
economy, ecology, legitimacy, mechanics, identity, interpretation, and portfolio
decisions.

**Decision rule:** A STORM field may name an affected repo and handoff, but must
not encode the consumer's behavior or approval.

**Evidence:** `README.md`, `PRODUCT_PLAN.md`,
`.roles/parliament/consumer-boundary-skeptic.md`, and
`docs/scenario-expansion.md`.

## STORM-P-05: Publisher Systems Carry Assets, Not Authority

**Status:** ACTIVE

**Statement:** FLETCH, CROP, PEBBLE, PROOF, SLICE, and future publisher systems
may package STORM artifacts, but publication does not strengthen forecast,
hazard, emergency-readiness, or downstream-adoption claims.

**Decision rule:** Generated or registered artifacts must retain owner repo,
asset kind, source custody, validation state, and downstream boundary notes.

**Evidence:** `.fletch/registries/storm-foundation-assets.json`,
`context/waves/2026-05-17-storm-foundation/pulses/pulse-04.md`, and
`.roles/stakeholders/evidence-custodian.md`.
