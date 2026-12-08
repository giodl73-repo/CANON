# Terrain and Climate Vocabulary

PORTO uses controlled vocabularies for environmental friction. These tags are not
game mechanics by themselves; downstream repos decide how to translate them into
movement rules, events, or costs.

## Terrain classes

| `terrain_class` | Meaning |
|---|---|
| `river_valley` | Lowland river corridor with crossings, flood risk, and water movement potential. |
| `road_corridor` | Established road or track corridor. |
| `upland` | Elevated terrain with grade and exposure. |
| `mountain_pass` | Constrained high-relief route with closure risk. |
| `forest` | Wooded terrain with visibility, maintenance, and pathfinding friction. |
| `wetland` | Marsh, fen, bog, or saturated ground with high seasonal friction. |
| `coast` | Coastal route or port-adjacent place. |
| `plain` | Open terrain with lower grade friction. |
| `urban` | Built-up district or dense settlement fabric. |
| `resource_field` | Quarry, clay pit, forest stand, mine, pasture, or other production landscape. |

## Climate tags

| Tag | Meaning |
|---|---|
| `temperate` | Broad temperate baseline. |
| `arid` | Water scarcity affects settlement and routes. |
| `cold_winter` | Winter conditions materially affect access. |
| `wet_winter` | Winter rains, mud, floods, or saturated roads affect access. |
| `hot_summer` | Heat materially affects labor or travel. |
| `monsoon` | Seasonal rainfall dominates access. |
| `highland` | Elevation materially changes weather and travel. |

## Seasonality tags

| Tag | Meaning |
|---|---|
| `all_season` | Normally passable year-round. |
| `wet_winter_degraded` | Slower or lower-capacity during wet winters. |
| `winter_closure_risk` | Closure or near-closure risk in winter. |
| `spring_flood_risk` | Spring melt or rains threaten crossing/access. |
| `dry_season_preferred` | Preferred during dry conditions. |
| `harvest_pressure` | Route demand spikes during harvest/market season. |

## Foundation rule

The first seed region must use at least two terrain classes and at least one
seasonality tag that changes route interpretation.

