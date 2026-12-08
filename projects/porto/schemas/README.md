# PORTO Schema Sketch

Status: foundation sketch  
Wave: PORTO Foundation, Pulse 2

PORTO schemas describe grounded place and route evidence. They are intentionally
small enough to hand-author in Markdown and strict enough to support later JSON
exports, route-cost reports, CROP indexing, PEBBLE packs, FLETCH registries, and
CERES bridge checks.

## Core schema families

| Schema | Purpose | File |
|---|---|---|
| Place | Settlement, site, district, landmark, or resource node. | [`place.md`](place.md) |
| Route | Connection between places with movement and risk constraints. | [`route.md`](route.md) |
| Terrain and climate | Controlled vocabularies for environmental friction. | [`terrain-climate.md`](terrain-climate.md) |
| Access profile | Reachability and supply burden around a place. | [`access-profile.md`](access-profile.md) |
| Source custody | Provisional vs. sourced evidence status. | [`source-custody.md`](source-custody.md) |
| Facility alignment | Boundary with RLINE general facility primitives. | [`facility-alignment.md`](facility-alignment.md) |

## Foundation invariants

1. Every place belongs to exactly one region.
2. Every route references two existing places in the same region unless marked as
   an external connector.
3. Every route has one primary travel mode, at least one terrain class, and a
   source-custody status.
4. Every access profile names the place, route set, reachable places, and supply
   burden being summarized.
5. Facility-like objects are not introduced as PORTO primitives until the RLINE
   general facilities layer is checked and the decision is documented.

## Minimal seed-region acceptance

The first seed region must include:

- 3-5 places,
- at least 4 route edges,
- at least 2 terrain classes,
- at least 1 seasonal constraint,
- source-custody notes for all hand-authored claims,
- 1 CERES bridge question that uses an access profile.

## Validation

```powershell
git grep -n "required" -- schemas\place.md schemas\route.md schemas\access-profile.md schemas\source-custody.md schemas\facility-alignment.md
git grep -n "terrain_class" -- schemas\terrain-climate.md schemas\route.md
git grep -n "RLINE" -- schemas\facility-alignment.md PRODUCT_PLAN.md README.md
```

