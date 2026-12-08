# Ash Vale Places

All places in this seed region use `source_status: provisional` and are
hand-authored for schema testing.

## Place index

| place_id | name | place_type | scale_band | terrain_context | climate_context | source_status |
|---|---|---|---|---|---|---|
| `riverford` | Riverford | settlement | town | `river_valley`, `road_corridor` | `temperate`, `wet_winter` | provisional |
| `hillkiln` | Hillkiln | settlement | village | `upland`, `resource_field` | `temperate`, `cold_winter` | provisional |
| `pineclay` | Pineclay Wood | resource_node | site | `forest`, `resource_field` | `temperate`, `wet_winter` | provisional |
| `southgate` | Southgate Roadhead | external_connector | regional | `road_corridor`, `plain` | `temperate`, `all_season` | provisional |

## Records

```yaml
place_id: riverford
name: Riverford
region_id: ash-vale
place_type: settlement
scale_band: town
location_note: Market town at the lower ford where upland road meets river traffic.
terrain_context: [river_valley, road_corridor]
climate_context: [temperate, wet_winter]
source_status: provisional
functions: [market, milling, civic_services, wagon_repair]
custody_note: Hand-authored foundation place for schema testing; requires later source backfill.
```

```yaml
place_id: hillkiln
name: Hillkiln
region_id: ash-vale
place_type: settlement
scale_band: village
location_note: Upland village near clay, charcoal, and small kiln sites.
terrain_context: [upland, resource_field]
climate_context: [temperate, cold_winter]
source_status: provisional
functions: [kiln_work, charcoal, small_forge_candidate]
custody_note: Hand-authored foundation place for schema testing; requires later source backfill.
```

```yaml
place_id: pineclay
name: Pineclay Wood
region_id: ash-vale
place_type: resource_node
scale_band: site
location_note: Forest and clay resource node northwest of Hillkiln.
terrain_context: [forest, resource_field]
climate_context: [temperate, wet_winter]
source_status: provisional
functions: [fuelwood, charcoal, clay]
custody_note: Hand-authored foundation resource node for schema testing; requires later source backfill.
```

```yaml
place_id: southgate
name: Southgate Roadhead
region_id: ash-vale
place_type: external_connector
scale_band: regional
location_note: Regional road connection to outside markets and imported stock.
terrain_context: [road_corridor, plain]
climate_context: [temperate, all_season]
source_status: provisional
functions: [regional_market_access, imported_inputs]
custody_note: Hand-authored external connector for schema testing; requires later source backfill.
```
