# PORTO Foundation Wave

Date: 2026-05-17

## Goal

Create PORTO as the Knowledge Systems repo for place, route, terrain, climate,
travel cost, and supply-access evidence.

## Scope

- Scaffold the repo and standard wave/pulse docs.
- Define the initial product thesis and non-goals.
- Record dependency-chain placement.
- Prepare the first schema and seed-region pulses.
- Keep PORTO inside TRACKER as `repos\knowledge-systems\porto`.

## Pulses

| Pulse | Title | Outcome | Validation |
|---:|---|---|---|
| 1 | Repo foundation and intake | Repo scaffold, skills, and TRACKER integration. | `git grep -n "PORTO" -- README.md PRODUCT_PLAN.md context\waves\PHASES.md` |
| 2 | Schema sketch | Place, route, terrain, climate, access profile, custody, and facility-alignment fields. | `git grep -n "required" -- schemas\place.md schemas\route.md schemas\access-profile.md schemas\source-custody.md schemas\facility-alignment.md` |
| 3 | Seed region | Provisional Ash Vale region with places, routes, access profiles, and a CERES bridge question. | `git grep -n "route_id:" -- regions\ash-vale\routes.md` |
| 4 | CERES bridge | Access-profile notes for CERES industries. | Cross-doc links from CERES/PORTO. |
| 5 | Validation contract | First deterministic route-cost checks. | Route-cost smoke command once code exists. |
| 6 | FLETCH registry seed | Publish Ash Vale place, route, access, and CERES bridge assets as local file registry rows. | `fletch registry validate --file .fletch\registries\porto-ash-vale-assets.json` |

## Dependency notes

PORTO is a Knowledge Systems source-corpus candidate. PROOF, CROP, PEBBLE, and
FLETCH are planned publisher layers. RLINE is the facility-primitive alignment
boundary, and RALLY is deferred until deterministic scenario runs exist.

