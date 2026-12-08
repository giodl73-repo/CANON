# FLORA Product Plan

## One-line product

FLORA is the plant-life knowledge system for portfolio worlds.

## Problem

Plants in settlement, history, and economy systems often appear only as crops,
wood, herbs, or scenery. That loses growth cycles, succession, soil depletion,
blight, coppice timing, orchard aging, invasive spread, medicinal knowledge, and
the hard limits that plant life places on settlement survival.

## Product promise

FLORA turns plant life into reviewable evidence artifacts. It lets a repo say
which plant or stand exists, where it grows, what cycle it follows, how it
regenerates or fails, and which downstream uses or threats depend on it.

## Core objects

| Object | Meaning |
|---|---|
| Plant record | Stable record for a plant, crop, tree, orchard, woodland stand, herb, fiber plant, or invasive species. |
| Habitat constraint | Climate, soil, water, terrain, or settlement edge condition that permits growth. |
| Growth cycle | Seasonal or multi-year cycle for planting, coppicing, fruiting, harvesting, dormancy, or decay. |
| Succession stage | Ecological transition such as fallow, scrub, young woodland, mature forest, orchard decline, or burned regrowth. |
| Use or threat | Downstream role such as food, fuel, timber, medicine, fiber, dye, blight, invasive pressure, or soil repair. |
| Evidence reference | Source path, source id, and optional anchor supporting a record. |

## First wave

**Wave:** FLORA Foundation

Goal: establish the repo, Rust core, CLI validator, first seed fixture, and
dependency-chain placement without prematurely building a full plant simulator.

Pulses:

1. **Repo foundation and intake** - scaffold docs, Rust workspace, skills, seed
   fixture, and TRACKER integration.
2. **Plant and habitat schema** - harden plant, habitat, and evidence rules.
3. **Growth and succession schema** - harden cycle, regeneration, blight, and
   downstream-use categories.
4. **Consumer probes** - test one fixture each for BANISH, CERES, PORTO, LUCIA,
   and CANON.
5. **Publisher contract** - define CROP/PEBBLE/FLETCH/PROOF output boundaries.

### Foundation acceptance checks

| Pulse | Acceptance check |
|---:|---|
| 1 | Rust workspace builds, seed fixture validates, and TRACKER records FLORA as a Knowledge Systems submodule. |
| 2 | Plant and habitat records distinguish evidence-backed growth constraints from generic terrain flavor. |
| 3 | Growth and succession records can explain why plant life changes food, fuel, medicine, materials, or land-use choices. |
| 4 | Consumer probes do not move BANISH mechanics, CERES economics, PORTO geography, LUCIA interpretation, or CANON identity into FLORA. |
| 5 | Publisher contract names generated artifacts and keeps fetch/cache/crop/render ownership outside FLORA. |

## Dependency placement

FLORA is a Knowledge Systems repo and source-corpus candidate. It may eventually
provide a runtime crate, but the first wave treats generated artifacts and
validation as safer than forcing downstream runtime linkage.

| System | Initial status | Reason |
|---|---|---|
| PROOF | Planned | Validate and render flora docs and generated status reports. |
| CROP | Planned | Index flora documents and crop plant/habitat neighborhoods. |
| PEBBLE | Planned | Package portable flora bundles for AI/context transfer. |
| FLETCH | Planned | Publish fetchable flora packs and registries downstream. |
| RLINE | Deferred | Extract shared ecology/timeline primitives only after repeated consumer need is proven. |
| SLICE | Planned later | Query flora documents once selectors stabilize. |
| ROLES | Planned | Add ecology/source-custody/downstream-readiness review panels after schema stabilizes. |

## Non-goals

- No full botany, forest, or farming simulation engine in the foundation wave.
- No CERES price/cost ownership, PORTO map ownership, or BANISH rules ownership.
- No LUCIA cultural interpretation policy or CANON identity ownership.
- No fetch/cache, graph-cut selection, portable pack, or rendering ownership.
- No shared RLINE extraction until at least two downstream repos need the same
  primitive.

## Validation commands

```powershell
cargo fmt --check
cargo test
cargo run -p flora-cli -- validate fixtures\seed-flora.json
git grep -n "FLORA" -- README.md PRODUCT_PLAN.md context\waves\PHASES.md
```
