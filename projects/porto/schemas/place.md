# Place Schema

A place is a settlement, site, district, landmark, or resource node that can
anchor routes, access profiles, and downstream game or CERES evidence.

## Required fields

| Field | Type | Required | Notes |
|---|---|---:|---|
| `place_id` | string | yes | Stable lowercase ID, unique within the region. |
| `name` | string | yes | Human-readable name. |
| `region_id` | string | yes | Region containing this place. |
| `place_type` | enum | yes | `settlement`, `site`, `district`, `landmark`, `resource_node`, `external_connector`. |
| `scale_band` | enum | yes | `hamlet`, `village`, `town`, `small_city`, `district`, `site`, `regional`. |
| `location_note` | string | yes | Human-readable approximate location; precise coordinates are optional in foundation. |
| `terrain_context` | list | yes | One or more terrain classes from `terrain-climate.md`. |
| `climate_context` | list | yes | One or more climate/seasonality tags from `terrain-climate.md`. |
| `source_status` | enum | yes | `provisional`, `partial`, `sourced`, `derived`. |

## Optional fields

| Field | Type | Notes |
|---|---|---|
| `coordinates` | object | Optional approximate coordinate pair or grid reference. |
| `population_band` | string | Approximate population range when relevant. |
| `functions` | list | Economic, civic, religious, military, resource, or transit functions. |
| `facility_refs` | list | References to facility records only after RLINE alignment is documented. |
| `notes` | string | Freeform explanation for boundary or confidence caveats. |

## Controlled values

### `place_type`

- `settlement`
- `site`
- `district`
- `landmark`
- `resource_node`
- `external_connector`

### `scale_band`

- `hamlet`
- `village`
- `town`
- `small_city`
- `district`
- `site`
- `regional`

## Example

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
functions: [market, milling, civic_services]
notes: Hand-authored foundation example; requires later source backfill.
```

