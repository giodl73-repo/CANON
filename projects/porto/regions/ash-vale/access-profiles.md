# Ash Vale Access Profiles

Access profiles summarize reachable places, route sets, and supply/customer
burden under stated assumptions. They are provisional until a route-cost contract
exists.

## Access profile index

| access_profile_id | place_id | assumption_set | reachable_places | supply_burden | customer_reach | source_status |
|---|---|---|---|---|---|---|
| `hillkiln-wagon-fair-weather` | hillkiln | fair weather, wagon-load where roads permit | riverford, pineclay, southgate | moderate | nearby_places | provisional |
| `hillkiln-wet-winter` | hillkiln | wet winter, wagon road degraded, pack routes preferred | riverford, pineclay | fragile | nearby_places | provisional |
| `riverford-regional-market` | riverford | all-season wagon movement to Southgate | hillkiln, pineclay, southgate | low | regional | provisional |

## Records

```yaml
access_profile_id: hillkiln-wagon-fair-weather
place_id: hillkiln
region_id: ash-vale
route_set: [riverford-hillkiln-wagon-road, hillkiln-pineclay-pack-track, hillkiln-southgate-upland-pass]
reachable_places: [riverford, pineclay, southgate]
assumption_set: fair weather, wagon-load on road, pack-load on tracks
supply_burden: moderate
customer_reach: nearby_places
risk_summary: [steep_grade, maintenance_burden, pack_load_limit]
source_status: provisional
ceres_bridge_notes: Hillkiln can support a small forge if fuel and clay are local and customer trips to Riverford remain reliable.
custody_note: Hand-authored foundation access profile; route-cost report not yet implemented.
```

```yaml
access_profile_id: hillkiln-wet-winter
place_id: hillkiln
region_id: ash-vale
route_set: [riverford-hillkiln-wagon-road, hillkiln-pineclay-pack-track]
reachable_places: [riverford, pineclay]
assumption_set: wet winter, wagon road degraded, pack-load preferred
supply_burden: fragile
customer_reach: nearby_places
risk_summary: [mud, maintenance_burden, pack_load_limit]
source_status: provisional
ceres_bridge_notes: Wet winter may turn a viable forge into a fragile one if charcoal or customer flow needs wagon reliability.
custody_note: Hand-authored foundation access profile; route-cost report not yet implemented.
```

```yaml
access_profile_id: riverford-regional-market
place_id: riverford
region_id: ash-vale
route_set: [riverford-southgate-road, riverford-hillkiln-wagon-road, riverford-pineclay-river-ford]
reachable_places: [hillkiln, pineclay, southgate]
assumption_set: all-season wagon to Southgate, fair-weather local connectors
supply_burden: low
customer_reach: regional
risk_summary: [political_toll, ford_dependency]
source_status: provisional
ceres_bridge_notes: Riverford is the stronger market-facing site; Hillkiln is the stronger resource-adjacent site.
custody_note: Hand-authored foundation access profile; route-cost report not yet implemented.
```
