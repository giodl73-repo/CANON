# GENES Product Plan

## Vision

GENES is the portfolio Knowledge System for family trees, kinship systems,
lineage, inheritance, succession, and household continuity.

It should let downstream systems model "family" broadly: bloodline descent,
adoption, fosterage, affinity/marriage, clan, house, legal wardship, ritual kin,
mentorship, patronage, and contested parentage can all exist in the same artifact
without GENES declaring one universal precedence rule.

## Waves

| Wave | Goal | Validation |
|---|---|---|
| Foundation | Rust workspace, seed schema, validation CLI, docs, and intake. | `cargo fmt --check`; `cargo test`; `cargo run -p genes-cli -- validate fixtures\seed-genes.json` |
| Consumer probes | Add first BANISH/LUCIA/CANON/RITE consumer fixtures and boundary docs. | Fixture validation plus panel-loop review. |
| Source custody | Define evidence/source expectations for genealogical and fictional lineage records. | Research note and source-backed fixture pass. |
| Publisher planning | Plan CROP/PEBBLE/FLETCH/PROOF packaging after fixture shape stabilizes. | Dependency tracker update and generated artifact sketch. |

## Initial Rust contract

| Type | Purpose |
|---|---|
| `SubjectRecord` | Person, household, house, clan, lineage, or institution. |
| `KinshipRelationship` | Directed kinship/affiliation edge under one or more inheritance systems. |
| `InheritanceSystem` | Named rule set such as bloodline, adoption, affinity, house, clan, legal, ritual, mentorship, or mixed. |
| `SuccessionClaim` | Claim by a subject against a target subject/system, with basis relationships, status, consequence, and evidence. |

## Dependency posture

| Dependency | Status | Reason |
|---|---|---|
| CANON | Planned artifact consumer/provider | Stable ids for people, houses, relationships, and claims. |
| LUCIA | Planned consumer | People-history and lineage interpretation remain in LUCIA. |
| RITE | Planned consumer/provider | Ritual kinship and legitimacy rules stay in RITE; GENES records kinship edges and claims. |
| MAXIM | Planned source support | Ground terminology and confusion checks before broad adoption. |
| CROP/PEBBLE/FLETCH/PROOF | Planned publisher layers | Publish validated GENES packs after fixture shape stabilizes. |
| RLINE/SLICE | Deferred extraction candidates | Extract shared graph/query primitives only after repeated consumer proof. |
| ROLES | Planned artifact | Add genealogy/source-custody/downstream-readiness panels after schema stabilizes. |

## Non-goals

- No legal advice or real-world inheritance adjudication.
- No universal cultural hierarchy for inheritance systems.
- No GEDCOM/import-export standardization in the foundation wave.
- No runtime simulation or graph database extraction before consumer fixtures
  prove repeated needs.
