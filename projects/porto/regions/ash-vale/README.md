# Ash Vale Seed Region

Status: provisional seed region
Wave: PORTO Foundation, Pulse 3

Ash Vale is a hand-authored test region for PORTO schema validation. It is not
authoritative geography. Its purpose is to prove that PORTO can describe places,
routes, terrain friction, seasonality, source custody, access profiles, and one
CERES industry-location question before downstream adoption.

## Contents

| Artifact | Purpose |
|---|---|
| [`places.md`](places.md) | Four places: town, village, resource node, and external connector. |
| [`routes.md`](routes.md) | Five route edges with terrain, seasonality, capacity, and risk. |
| [`access-profiles.md`](access-profiles.md) | Reachability and supply burden summaries. |
| [`ceres-bridge.md`](ceres-bridge.md) | One concrete CERES industry-location question. |
| [`rubric-scorecard.md`](rubric-scorecard.md) | First PORTO rubric score for Ash Vale. |

## Acceptance checklist

| Requirement | Status | Evidence |
|---|---|---|
| 3-5 places | pass | 4 places in `places.md`. |
| At least 4 route edges | pass | 5 routes in `routes.md`. |
| At least 2 terrain classes | pass | `river_valley`, `road_corridor`, `upland`, `forest`, `resource_field`. |
| At least 1 seasonal constraint | pass | `wet_winter_degraded`, `spring_flood_risk`, `winter_closure_risk`. |
| Source-custody notes | pass | All places, routes, and access profiles are `provisional` with custody notes. |
| CERES bridge question | pass | `ceres-bridge.md` tests a forge fuel/customer reach question. |

## Source custody

Every claim in Ash Vale is `provisional`: hand-authored for schema testing. Do
not treat this region as sourced geography until a later source-backfill pulse
attaches references and publisher artifacts.
