# CANON Product Plan

## One-line product

CANON is the canonical identity and continuity system for portfolio knowledge.

## Problem

Knowledge repos accumulate repeated names, aliases, decisions, events, concepts,
places, facilities, and source references. Without a canonical layer, LUCIA,
MAXIM, CERES, PORTO, and TRACKER each solve identity and continuity locally.
That creates drift: the same thing appears under many names, events lose their
evidence, and timelines become hard to compare.

## Product promise

CANON turns identity and continuity into reviewable artifacts. It lets a repo
say which entity is canonical, which aliases are exact or only related, which
events changed the canon, and which evidence supports the claim.

## Core objects

| Object | Meaning |
|---|---|
| Canon entity | Stable identity for a person, place, work, concept, institution, facility, material, repo, or project. |
| Alias | A name or label connected to a canonical entity with scoped equivalence. |
| Evidence reference | Source path, source id, and optional anchor supporting an identity or event. |
| Continuity event | Decision, historical event, source backfill, schema change, dependency change, or publication that changes continuity. |
| Canon document | Portable bundle of entities and events that can be validated or packed downstream. |

## First wave

**Wave:** CANON Foundation

Goal: establish the repo, Rust core, CLI validator, first seed fixture, and
dependency-chain placement without prematurely extracting shared history kernels.

Pulses:

1. **Repo foundation and intake** - scaffold docs, Rust workspace, skills, seed
   fixture, and TRACKER integration.
2. **Identity schema** - harden entity, alias, evidence, and validation rules.
3. **Continuity schema** - harden event, participant, consequence, and timeline
   rules.
4. **Consumer probes** - test one fixture each for LUCIA, PORTO, CERES, BANISH,
   and TRACKER.
5. **Publisher contract** - define CROP/PEBBLE/FLETCH/PROOF output boundaries.

### Foundation acceptance checks

| Pulse | Acceptance check |
|---:|---|
| 1 | Rust workspace builds, seed fixture validates, and TRACKER records CANON as a Knowledge Systems submodule. |
| 2 | Entity and alias rules distinguish exact aliases from related-but-distinct names. |
| 3 | Continuity events validate participant references, evidence, and consequences. |
| 4 | Consumer probes do not move LUCIA prose, PORTO geography, CERES economics, BANISH mechanics, or TRACKER policy into CANON. |
| 5 | Publisher contract names generated artifacts and keeps fetch/cache/crop/render ownership outside CANON. |

## Dependency placement

CANON is a Knowledge Systems repo and source-corpus candidate. It may eventually
provide a runtime crate, but the first wave treats generated artifacts and
validation as safer than forcing downstream runtime linkage.

| System | Initial status | Reason |
|---|---|---|
| PROOF | Planned | Validate and render canon docs and generated status reports. |
| CROP | Planned | Index canon documents and crop identity/continuity neighborhoods. |
| PEBBLE | Planned | Package portable canon bundles for AI/context transfer. |
| FLETCH | Planned | Publish fetchable canon packs and registries downstream. |
| RLINE | Deferred | Extract history/context primitives only after repeated consumer need is proven. |
| SLICE | Planned later | Query canon documents once selectors stabilize. |
| ROLES | Planned | Add identity, source-custody, and continuity review panels after schema stabilizes. |

## Non-goals

- No general-purpose knowledge graph database in the foundation wave.
- No LUCIA chapter rewriting or historical interpretation policy.
- No PORTO map ownership, CERES economic ownership, or MAXIM guide ownership.
- No fetch/cache, graph-cut selection, portable pack, or rendering ownership.
- No shared RLINE extraction until at least two downstream repos need the same
  primitive.

## Validation commands

```powershell
cargo fmt --check
cargo test
cargo run -p canon-cli -- validate fixtures\seed-canon.json
git grep -n "CANON" -- README.md PRODUCT_PLAN.md context\waves\PHASES.md
```
