# PORTO Product Plan

## One-line product

PORTO is the route-and-place knowledge system for grounded game worlds and
local-production simulations.

## Problem

Current game and knowledge repos can describe industries, factions, scenes, and
play loops, but they do not yet share a grounded place layer. Without that layer,
travel costs, supply constraints, settlement reach, terrain risk, climate
pressure, and route fragility become ad hoc per repo.

## Product promise

PORTO makes place legible. It turns settlement location, terrain, climate,
routes, and travel cost into reusable evidence that other repos can cite, test,
and adapt.

## Core objects

| Object | Meaning |
|---|---|
| Place | Settlement, site, district, landmark, or resource node. |
| Route | A connection between places with distance, mode, terrain, seasonality, and risk. |
| Region | A bounded collection of places and routes with shared climate and constraints. |
| Access profile | The reachability and supply burden around a place. |
| Route-cost report | Deterministic estimate of movement effort, time, risk, and bottlenecks. |
| Evidence packet | Portable bundle that downstream repos can consume without inheriting PORTO policy. |

## First wave

**Wave:** PORTO Foundation

Goal: establish the repo, schemas, seed-region outline, and first validation
contracts without prematurely building a full simulator.

Pulses:

1. **Repo foundation and intake** - scaffold docs, wave records, skills, and
   TRACKER integration.
2. **Schema sketch** - define place, route, terrain, climate, and access fields.
3. **Seed region** - author a tiny region with 3-5 settlements and route edges.
4. **CERES bridge** - document how PORTO access profiles constrain CERES
   industries.
5. **Validation contract** - define the first deterministic route-cost checks.

### Foundation acceptance checks

| Pulse | Acceptance check |
|---:|---|
| 2 | Schema sketch defines required place fields, route fields, terrain classes, climate/seasonality fields, access-profile fields, provisional source-custody fields, and RLINE facility-alignment rules. |
| 3 | Seed region has 3-5 places, at least 4 route edges, at least 2 terrain classes, at least 1 seasonal constraint, and clear provisional-custody notes. |
| 4 | CERES bridge tests one concrete industry-location question using a PORTO access profile without moving CERES economic formulas into PORTO. |
| 5 | Route-cost contract names input variables, output units, deterministic assumptions, and the command or checklist that validates a report. |

Promotion beyond draft seed also requires a score from
[`QUALITY_RUBRIC.md`](QUALITY_RUBRIC.md). Consumer-facing artifacts must meet the
Consumer candidate threshold before BANISH, CERES, QUEST, or TRACKER treat them
as reusable evidence.

## Dependency placement

PORTO is a Knowledge Systems repo and source-corpus candidate. It should publish
structured artifacts to downstream repos rather than becoming a runtime
dependency too early.

| System | Initial status | Reason |
|---|---|---|
| PROOF | Planned | Validate Markdown and generated evidence docs. |
| CROP | Planned | Index and crop region/place/route corpus slices. |
| PEBBLE | Planned | Package portable context bundles for consumers. |
| FLETCH | Planned | Publish fetchable PORTO region packs downstream. |
| RALLY | Planned later | Use only if deterministic route scenarios need shared run/report evidence. |
| RLINE | Planned | Reuse or align with `rfacility-core` general facility primitives instead of defining PORTO-only facility abstractions. |
| ROLES | Planned | Add review roles for geography, logistics, and worldbuilding realism. |

## Non-goals

- No full GIS engine in the foundation wave.
- No procedural world generator in the foundation wave.
- No game-specific encounter, faction, or economy policy.
- No direct product-to-product dependency from games into CERES through PORTO.
- No duplicate facility model if RLINE's general facilities cover the reusable
  primitive; PORTO should own placement, access, and route constraints around
  facilities.

## Provisional source custody

The first seed region may be hand-authored so PORTO can prove its schema and
consumer shape quickly. Hand-authored place, route, terrain, or climate claims
must be marked provisional until a later source-backfill pulse attaches
authentic references and publisher artifacts through PROOF, CROP, PEBBLE, and
FLETCH.

## Validation commands

```powershell
git grep -n "PORTO" -- README.md PRODUCT_PLAN.md context\waves\PHASES.md
git grep -n "Consumer candidate" -- QUALITY_RUBRIC.md PRODUCT_PLAN.md
git status --short
```

