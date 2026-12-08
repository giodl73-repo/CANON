# Ash Vale Routes

All routes use `source_status: provisional` and are hand-authored for schema
testing. Route records intentionally include seasonality and risk tags so Pulse 5
can later define deterministic route-cost reports.

## Route index

| route_id | from | to | mode | distance_band | terrain_class | seasonality | capacity_band | source_status |
|---|---|---|---|---|---|---|---|---|
| `riverford-hillkiln-wagon-road` | riverford | hillkiln | wagon | day | `road_corridor`, `upland` | `wet_winter_degraded` | wagon_load | provisional |
| `hillkiln-pineclay-pack-track` | hillkiln | pineclay | pack_animal | near | `forest`, `resource_field` | `wet_winter_degraded` | pack_load | provisional |
| `riverford-southgate-road` | riverford | southgate | wagon | day | `road_corridor`, `plain` | `all_season` | wagon_load | provisional |
| `riverford-pineclay-river-ford` | riverford | pineclay | mixed | day | `river_valley`, `forest` | `spring_flood_risk` | cart_load | provisional |
| `hillkiln-southgate-upland-pass` | hillkiln | southgate | pack_animal | multi_day | `upland`, `mountain_pass` | `winter_closure_risk` | pack_load | provisional |

## Records

```yaml
route_id: riverford-hillkiln-wagon-road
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
risk_note: Winter mud and grade reduce reliability for heavy fuel or ore loads.
custody_note: Hand-authored foundation route; requires later source backfill.
```

```yaml
route_id: hillkiln-pineclay-pack-track
region_id: ash-vale
from_place_id: hillkiln
to_place_id: pineclay
travel_mode: pack_animal
distance_band: near
terrain_class: [forest, resource_field]
seasonality: [wet_winter_degraded]
capacity_band: pack_load
risk_tags: [mud, maintenance_burden, weather_exposure]
source_status: provisional
distance_estimate: half-day pack track
risk_note: Good for small charcoal or clay loads, weak for bulk wagon movement.
custody_note: Hand-authored foundation route; requires later source backfill.
```

```yaml
route_id: riverford-southgate-road
region_id: ash-vale
from_place_id: riverford
to_place_id: southgate
travel_mode: wagon
distance_band: day
terrain_class: [road_corridor, plain]
seasonality: [all_season]
capacity_band: wagon_load
risk_tags: [political_toll]
source_status: provisional
distance_estimate: one easy wagon day
risk_note: Primary outside-market link; tolls matter more than terrain.
custody_note: Hand-authored foundation route; requires later source backfill.
```

```yaml
route_id: riverford-pineclay-river-ford
region_id: ash-vale
from_place_id: riverford
to_place_id: pineclay
travel_mode: mixed
distance_band: day
terrain_class: [river_valley, forest]
seasonality: [spring_flood_risk]
capacity_band: cart_load
risk_tags: [ford_dependency, flood, capacity_bottleneck]
source_status: provisional
distance_estimate: one day if ford is usable
risk_note: Useful shortcut when ford is open; unreliable during spring flood.
custody_note: Hand-authored foundation route; requires later source backfill.
```

```yaml
route_id: hillkiln-southgate-upland-pass
region_id: ash-vale
from_place_id: hillkiln
to_place_id: southgate
travel_mode: pack_animal
distance_band: multi_day
terrain_class: [upland, mountain_pass]
seasonality: [winter_closure_risk]
capacity_band: pack_load
risk_tags: [snow, steep_grade, weather_exposure]
source_status: provisional
distance_estimate: two to three pack days
risk_note: Emergency or seasonal bypass, not preferred for routine industry supply.
custody_note: Hand-authored foundation route; requires later source backfill.
```
