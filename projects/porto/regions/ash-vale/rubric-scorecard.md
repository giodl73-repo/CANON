# Ash Vale Rubric Scorecard

Status: provisional scorecard  
Rubric: [`..\..\QUALITY_RUBRIC.md`](..\..\QUALITY_RUBRIC.md)  
Research basis:
[`..\..\research\board-game-map-rubric-analysis.md`](..\..\research\board-game-map-rubric-analysis.md)

Ash Vale currently meets the **Internal PORTO baseline** threshold, not the
**Consumer candidate** threshold. It is useful for PORTO schema development and
BANISH/CERES discussion, but it should not be published as reusable downstream
evidence until source custody and route-cost readiness improve.

## Score

| Element | Score | Evidence | Gap before consumer candidate |
|---|---:|---|---|
| Place definition | 3 | Four places define type, scale, region, terrain/climate context, functions, and custody notes in `places.md`. | Add source-backed or generated cross-links to route/access records. |
| Route definition | 3 | Five routes define endpoints, mode, distance band, terrain, seasonality, capacity, risk tags, and custody notes in `routes.md`. | Convert distance/risk notes into route-cost inputs. |
| Terrain and climate | 3 | Terrain and seasonality affect mud, flood, winter closure, grade, and weather exposure across route records. | Attach controlled-vocabulary definitions to scoring effects. |
| Access profile | 3 | Profiles name route sets, reachable places, assumption sets, supply burden, customer reach, and CERES notes. | Quantify burden with route-cost outputs. |
| Source custody | 2 | Region README states every claim is provisional and hand-authored for schema testing. | Add cited, derived, or generated custody for consumer-facing evidence. |
| Facility alignment | 3 | CERES bridge separates PORTO access burden, CERES economics, RLINE facility primitives, and game mechanics. | Link to concrete CERES `FacilitySpec` projections when a facility packet exists. |
| Route-cost readiness | 2 | Route fields name distance bands, modes, capacity, seasonality, and risks. | Add deterministic route-cost checklist or command. |
| Consumer usefulness | 3 | CERES bridge asks a concrete Hillkiln-vs-Riverford forge-location question. | Export a packet or report that BANISH/CERES can consume without interpretation drift. |

**Total score:** 22 / 32

## Promotion decision

| Threshold | Result |
|---|---|
| Draft seed, 14 / 32 | Pass. |
| Internal PORTO baseline, 22 / 32 | Pass. |
| Consumer candidate, 27 / 32 | Hold. Source custody and route-cost readiness are below 3. |
| Published evidence packet, 30 / 32 | Hold. Source custody is not yet 4. |

## Required follow-up pulses

1. Define route-cost input/output units for route records.
2. Add source-backfill or generated-custody examples for at least one place and
   one route.
3. Link one CERES facility projection to one PORTO access profile without moving
   CERES economics into PORTO.
