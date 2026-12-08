# PORTO Quality Rubric

Status: foundation rubric  
Applies to: regions, places, routes, access profiles, route-cost reports, and
downstream evidence packets

PORTO artifacts must be scored before promotion from a draft seed into a
consumer-facing region pack. The rubric is intentionally strict: a useful map is
not just named places, but connected evidence about access, friction, risk,
seasonality, custody, and downstream fit.

## Scoring scale

| Score | Meaning |
|---:|---|
| 0 | Missing, contradictory, or impossible to review. |
| 1 | Present but vague, uncited, or not connected to neighboring artifacts. |
| 2 | Usable foundation detail with clear provisional status and no obvious contradictions. |
| 3 | Strong evidence with specific fields, cross-links, and repeatable review checks. |
| 4 | Consumer-ready: sourced or explicitly bounded, internally consistent, and ready for downstream packet/export use. |

## Element rubric

| Element | 0 | 2 | 4 |
|---|---|---|---|
| Place definition | Place is absent or only named. | Place has type, region, role, constraints, and provisional custody. | Place is linked to routes, access profile, source notes, and downstream use cases. |
| Route definition | Route endpoints, mode, or direction are unclear. | Route references valid places, mode, terrain, distance/effort proxy, and custody. | Route includes seasonality, chokepoints, risks, assumptions, and route-cost inputs. |
| Terrain and climate | Environment is generic flavor text. | Terrain and seasonal constraints use controlled vocabulary. | Terrain/climate constraints directly affect movement, access, supply, or site viability. |
| Access profile | Reachability is not summarized. | Profile names reachable places, route set, bottlenecks, and supply burden. | Profile supports a concrete CERES/game question with explicit tradeoffs and failure modes. |
| Source custody | Claims have no provenance status. | Each claim is marked provisional, derived, cited, or generated. | Custody is specific enough for PROOF/CROP/PEBBLE/FLETCH publication planning. |
| Facility alignment | Facility-like data duplicates PORTO-only primitives. | Facility references are separated from place/route constraints. | Facility references align with RLINE `rfacility-core` and CERES owns the economics. |
| Route-cost readiness | No deterministic inputs or outputs are named. | Inputs and output units are named, even if calculation remains checklist-based. | A repeatable route-cost command or checklist can reproduce the same result. |
| Consumer usefulness | Artifact is interesting but not actionable. | Artifact answers at least one CERES, BANISH, QUEST, or TRACKER question. | Artifact can be exported or cited by a downstream repo without inheriting PORTO policy. |

## Promotion thresholds

| Level | Minimum total | Additional gates |
|---|---:|---|
| Draft seed | 14 / 32 | No score may be 0 for place, route, terrain/climate, or source custody. |
| Internal PORTO baseline | 22 / 32 | No score may be 0; access profile and source custody must each score at least 2. |
| Consumer candidate | 27 / 32 | Source custody, access profile, route-cost readiness, and consumer usefulness must each score at least 3. |
| Published evidence packet | 30 / 32 | Source custody must score 4, and every downstream claim must name its owning system boundary. |

## Review rule

The Validation Editor owns the scorecard, but panel roles must challenge their
own domain scores:

- Place Cartographer: place definition and cross-links.
- Route Logistician: route definition and route-cost readiness.
- Terrain Climatologist: terrain and climate constraints.
- Game Systems Adapter: consumer usefulness.
- Source Custodian: source custody.
- CERES Consumer: access profile and facility/economy boundary.

Any score below 2 must create a follow-up pulse or remain explicitly labeled as
provisional.

## Board-game map scoring guidance

Use [`research\board-game-map-rubric-analysis.md`](research\board-game-map-rubric-analysis.md)
when scoring artifacts intended for BANISH, QUEST, TIGRIS, HUNT, AMAZE, or other
game consumers. Board-game-facing maps should score topology, route pressure,
terrain consequences, access assumptions, and facility/economy boundaries rather
than visual map flavor alone.

## BANISH ten-game pack gate

For BANISH game seeds that claim PORTO support, the PORTO-facing rubric score
must answer three questions before prototype planning:

1. Which place, route, terrain, climate, or access constraint drives the central
   player choice?
2. Which route-cost or access-profile field would make the choice repeatable?
3. Which downstream system owns the non-map consequence?

A BANISH seed that uses map language but cannot answer those questions should
score at most 2 on PORTO map/access readiness.
