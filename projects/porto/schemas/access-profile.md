# Access Profile Schema

An access profile summarizes what a place can reach, what can reach it, and what
supply or travel burden surrounds it.

## Required fields

| Field | Type | Required | Notes |
|---|---|---:|---|
| `access_profile_id` | string | yes | Stable lowercase ID. |
| `place_id` | string | yes | Place being summarized. |
| `region_id` | string | yes | Region containing the profile. |
| `route_set` | list | yes | Route IDs included in the profile. |
| `reachable_places` | list | yes | Places reachable under the stated assumptions. |
| `assumption_set` | string | yes | Baseline assumptions such as season, mode, and capacity. |
| `supply_burden` | enum | yes | `low`, `moderate`, `high`, `fragile`, `unknown`. |
| `customer_reach` | enum | yes | `local_only`, `nearby_places`, `regional`, `unknown`. |
| `risk_summary` | list | yes | Main route or environmental risks. |
| `source_status` | enum | yes | `provisional`, `partial`, `sourced`, `derived`. |

## Optional fields

| Field | Type | Notes |
|---|---|---|
| `ceres_bridge_notes` | string | How this profile affects an industry-location question. |
| `route_cost_refs` | list | Route-cost report IDs once those exist. |
| `facility_refs` | list | Facility references after RLINE alignment is documented. |

## Example

```yaml
access_profile_id: riverford-wagon-wet-winter
place_id: riverford
region_id: ash-vale
route_set: [riverford-to-hillkiln-road, riverford-to-millbend-ford]
reachable_places: [hillkiln, millbend]
assumption_set: wet winter, wagon-load capacity
supply_burden: moderate
customer_reach: nearby_places
risk_summary: [mud, ford_dependency]
source_status: provisional
ceres_bridge_notes: Use to test whether kiln fuel and town customers remain reachable for a small forge.
```

