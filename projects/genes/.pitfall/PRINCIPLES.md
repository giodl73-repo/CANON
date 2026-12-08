# GENES Principles

## GENES-P-01: Kinship Is Typed And Scoped

**Statement:** GENES records relationship kinds, direction, active systems, evidence,
and uncertainty rather than flattening everything into one family-tree edge.

**Decision rule:** Reject a relationship model that cannot distinguish biological
parentage, adoption, fosterage, affinity, house or clan membership, ritual kin,
mentorship, patronage, and contested parentage.

**Evidence:** `README.md`, `QUALITY_RUBRIC.md`, `.roles/parliament/kinship-steward.md`,
and `crates/genes-core/src/lib.rs`.

**Status:** ACTIVE

## GENES-P-02: Inheritance Consequences Stay System-Scoped

**Statement:** A succession consequence belongs to a named inheritance system or
claim; GENES does not create one global precedence order.

**Decision rule:** Require every promoted succession claim to name its claimant,
target, system, status, basis relationships, consequence, and evidence.

**Evidence:** `PRODUCT_PLAN.md`, `QUALITY_RUBRIC.md`,
`.roles/parliament/inheritance-systems-keeper.md`, and `fixtures/seed-genes.json`.

**Status:** ACTIVE

## GENES-P-03: Conflict Is Preserved Before It Is Resolved

**Statement:** GENES keeps competing and contested claims inspectable instead of
silently manufacturing consensus.

**Decision rule:** Prefer separate claim records with explicit status and evidence
over rewriting a contested relationship as final truth.

**Evidence:** `.roles/parliament/claim-conflict-reviewer.md`,
`fixtures/seed-genes.json`, and `fixtures/bad-genes.json`.

**Status:** ACTIVE

## GENES-P-04: Consumers Own Their Interpretations

**Statement:** GENES provides kinship, inheritance, and claim records while sibling
repos retain their own identity, narrative, ritual, economic, geographic, and
gameplay decisions.

**Decision rule:** A GENES field may record a kinship fact or claim, but must not
decide LUCIA interpretation, CANON identity governance, RITE legitimacy, CERES
economics, PORTO geography, BANISH mechanics, or TRACKER policy.

**Evidence:** `README.md`, `PRODUCT_PLAN.md`,
`.roles/parliament/consumer-boundary-skeptic.md`, and
`docs/community-lineage-expansion.md`.

**Status:** ACTIVE

## GENES-P-05: Publisher Systems Carry Assets, Not Authority

**Statement:** FLETCH, CROP, PEBBLE, PROOF, SLICE, and future publisher systems may
package GENES artifacts, but publication does not strengthen a kinship,
inheritance, source, or consumer-readiness claim.

**Decision rule:** Generated or registered artifacts must retain owner repo, asset
kind, source custody, validation state, and downstream boundary notes.

**Evidence:** `.fletch/registries/genes-foundation-assets.json`,
`context/waves/2026-05-17-genes-foundation/pulses/pulse-04.md`, and
`.roles/stakeholders/evidence-custodian.md`.

**Status:** ACTIVE
