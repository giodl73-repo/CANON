# Route Schema

A route is a connection between places with movement, terrain, seasonality,
capacity, and risk attributes.

## Required fields

| Field | Type | Required | Notes |
|---|---|---:|---|
| `route_id` | string | yes | Stable lowercase ID, unique within the region. |
| `region_id` | string | yes | Region containing the route. |
| `from_place_id` | string | yes | Existing place ID. |
| `to_place_id` | string | yes | Existing place ID or external connector. |
| `travel_mode` | enum | yes | `foot`, `cart`, `pack_animal`, `wagon`, `river`, `coastal`, `rail`, `road_vehicle`, `mixed`. |
| `distance_band` | enum | yes | `local`, `near`, `day`, `multi_day`, `regional`, `long`. |
| `terrain_class` | list | yes | One or more terrain classes from `terrain-climate.md`. |
| `seasonality` | list | yes | One or more seasonality tags from `terrain-climate.md`. |
| `capacity_band` | enum | yes | `person_only`, `pack_load`, `cart_load`, `wagon_load`, `bulk`, `unknown`. |
| `risk_tags` | list | yes | Route fragility tags; can be empty only if `risk_note` explains why. |
| `source_status` | enum | yes | `provisional`, `partial`, `sourced`, `derived`. |

## Optional fields

| Field | Type | Notes |
|---|---|---|
| `distance_estimate` | string | Human-readable estimate such as `8-12 km` or `one hard day`. |
| `travel_time_estimate` | string | Human-readable baseline time. |
| `seasonal_closure` | string | Closure or degradation details. |
| `risk_note` | string | Explanation of risk tags and uncertainties. |
| `source_refs` | list | Source IDs once source custody is backfilled. |

## Risk tags

- `flood`
- `snow`
- `mud`
- `steep_grade`
- `bridge_dependency`
- `ford_dependency`
- `banditry`
- `political_toll`
- `capacity_bottleneck`
- `maintenance_burden`
- `weather_exposure`

## Example

```yaml
route_id: riverford-to-hillkiln-road
region_id: ash-vale
from_place_id: riverford
to_place_id: hillkiln
travel_mode: wagon
distance_band: day
terrain_class: [road_corridor, upland]
seasonality: [wet_winter_degraded]
capacity_band: wagon_load
risk_tags: [mud, steep_grade, maintenance_burden]
source_status: provisional
distance_estimate: one wagon day in fair weather
risk_note: Hand-authored foundation route; slope and winter mud need source backfill.
```

