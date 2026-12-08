# Ash Vale CERES Bridge Question

## Question

Would a small shared forge be more viable at **Hillkiln** or **Riverford** once
PORTO access profiles are considered?

## Why this is a PORTO question

CERES can evaluate forge economics: capital cost, throughput, payback,
cooperative membership, and civic service burden. PORTO does not change those
formulas. PORTO adds the place and route constraints that decide whether the same
facility has reliable input access and customer reach.

## Candidate locations

| Place | PORTO access evidence | CERES implication |
|---|---|---|
| Hillkiln | Resource-adjacent village with fuel/clay access but fragile wet-winter wagon reliability. | Potentially strong for local fuel and small repair work; customer reach may cap market lens and stress winter operations. |
| Riverford | Town with regional market access and lower supply burden, but farther from resource node. | Stronger customer reach and imported-input access; may pay more for local fuel/resource movement. |

## Access profiles used

- `hillkiln-wagon-fair-weather`
- `hillkiln-wet-winter`
- `riverford-regional-market`

## Provisional finding

Use Hillkiln when the CERES scenario values resource adjacency and cooperative
repair access. Use Riverford when the scenario values customer reach, imported
stock, and market throughput. This is a provisional bridge finding only; a later
route-cost contract must quantify the burden before CERES consumes it as
evidence.

## Boundary

- PORTO owns: route reliability, access burden, terrain/seasonality constraints.
- CERES owns: forge economics and market/cooperative/civic viability.
- RLINE owns: reusable facility primitives through `rfacility-core`.
- Game repos own: mechanics, quests, build actions, or player-facing outcomes.
