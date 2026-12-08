# PORTO Capability Expansion

Source: `porto-expansion` agent run.  
Status: proposal set for rubric-driven expansion.

PORTO should expand through validated place, route, topology, and access
capabilities while keeping game rules, economics, rendering, and runtime
simulation in downstream repos.

## Capability candidates

| Capability id | Title | Pressure |
|---|---|---|
| `porto-capability:route-cost-v1` | Route-cost report v1 | deterministic travel burden |
| `porto-capability:route-cost-checklist` | Route-cost checklist | repeatable pre-code checklist |
| `porto-capability:cost-unit-vocabulary` | Cost unit vocabulary | days, action points, supply burden, closure risk |
| `porto-capability:terrain-effect-table` | Terrain effect table | movement, supply, extraction, and site effects |
| `porto-capability:seasonality-effect-table` | Seasonality effect table | wet winter, flood, closure, dry-season, harvest pressure |
| `porto-capability:risk-tag-severity` | Risk severity bands | low/moderate/high/closure route risk |
| `porto-capability:capacity-band-detail` | Capacity band detail | person, pack, cart, wagon, bulk throughput |
| `porto-capability:route-assumption-sets` | Route assumption sets | fair-weather, wet-winter, flood, closure, emergency assumptions |
| `porto-capability:route-cost-fixtures` | Route-cost fixtures | expected outputs for Ash Vale routes |
| `porto-capability:access-burden-scale` | Access burden scale | low/moderate/high/fragile/unknown access |
| `porto-capability:customer-reach-scale` | Customer reach scale | local, nearby, regional, external reach |
| `porto-capability:route-closure-model` | Closure model | seasonal near-closure versus degradation |
| `porto-capability:bottleneck-record` | Bottleneck records | bridges, fords, passes, chokepoints, maintenance dependencies |
| `porto-capability:route-confidence-field` | Route confidence field | approximate, inferred, generated, sourced reliability |
| `porto-capability:deterministic-smoke-command` | Smoke validation command | reproducible cost reports |
| `porto-capability:region-pack-template` | Region pack template | standard region artifact layout |
| `porto-capability:place-crosslinks` | Place cross-links | places linked to routes, access, functions, custody |
| `porto-capability:regional-connector-schema` | Regional connector schema | external connectors and boundary links |
| `porto-capability:district-place-support` | District support | urban districts as places |
| `porto-capability:resource-node-patterns` | Resource node patterns | quarry, clay, forest, mine, pasture, water, port nodes |
| `porto-capability:market-node-patterns` | Market node patterns | town, roadhead, port, fair, civic service reach |
| `porto-capability:node-edge-topology` | Node-edge topology tag | route-network artifacts |
| `porto-capability:area-adjacency-topology` | Area adjacency topology | area/hex adjacency without named roads |
| `porto-capability:hybrid-network-topology` | Hybrid topology | routes, regions, resource fields, facility references |
| `porto-capability:map-scale-band` | Map scale bands | local, district, regional, long-route, campaign scales |
| `porto-capability:approx-coordinate-field` | Approx coordinate guidance | optional grid or rough coordinate conventions |
| `porto-capability:route-directionality` | Directional route burden | uphill, current, tide, toll, evacuation asymmetry |
| `porto-capability:alternate-route-set` | Alternate route sets | primary, seasonal bypass, emergency bypass, failed-route options |
| `porto-capability:place-function-vocabulary` | Place function vocabulary | market, milling, civic, repair, transit, extraction, storage |
| `porto-capability:region-boundary-note` | Region boundary note | what is included/excluded and why |
| `porto-capability:source-backfill-pulse` | Source backfill pulse | provisional claims upgraded to sourced claims |
| `porto-capability:claim-level-custody` | Claim-level custody | custody per place, route, terrain, risk, access claim |
| `porto-capability:generated-custody-status` | Generated custody status | generated versus provisional versus sourced data |
| `porto-capability:source-ref-schema` | Source reference schema | source IDs, coverage notes, reviewed dates |
| `porto-capability:evidence-packet-v1` | Evidence packet v1 | place, route, access, cost, custody, boundary bundle |
| `porto-capability:ceres-access-packet` | CERES access packet | access burden and customer reach without CERES formulas |
| `porto-capability:banish-survival-packet` | BANISH survival packet | isolation, route failure, supply burden, refuge reach |
| `porto-capability:quest-travel-packet` | QUEST travel packet | travel costs, chokepoints, route risks |
| `porto-capability:tigris-map-packet` | TIGRIS map packet | topology and pressure variables |
| `porto-capability:crop-region-index` | CROP region index | index region/place/route/access slices |
| `porto-capability:pebble-context-pack` | PEBBLE context pack | portable bounded PORTO evidence |
| `porto-capability:fletch-region-registry` | FLETCH registry | fetchable region-pack manifest |
| `porto-capability:proof-doc-validation` | PROOF validation | headings, fields, links, custody claims |
| `porto-capability:packet-boundary-statement` | Packet boundary statement | PORTO/CERES/RLINE/game ownership separation |
| `porto-capability:consumer-readiness-badge` | Readiness badge | draft seed, internal baseline, candidate, published packet |
| `porto-capability:ceres-facility-ref-bridge` | CERES facility refs | access profiles linked to facility specs by reference |
| `porto-capability:forge-location-pattern` | Forge location pattern | resource-adjacent versus market-adjacent siting |
| `porto-capability:bakery-location-pattern` | Bakery location pattern | grain, fuel, customer, wagon access |
| `porto-capability:loom-location-pattern` | Loom location pattern | fiber input, market reach, wet-season movement |
| `porto-capability:market-access-pattern` | Market access pattern | settlement market reach and fragile connectors |
| `porto-capability:winter-isolation-pattern` | Winter isolation pattern | winter route loss or capacity collapse |
| `porto-capability:flood-season-pattern` | Flood season pattern | ford, river valley, wetland access failures |
| `porto-capability:emergency-bypass-pattern` | Emergency bypass pattern | pack-only or multi-day bypass routes |
| `porto-capability:toll-and-control-pattern` | Toll/control pattern | political toll/control versus terrain friction |
| `porto-capability:supply-fragility-pattern` | Supply fragility pattern | inputs/customers dependent on one fragile edge |
| `porto-capability:campaign-region-question` | Campaign region question | one concrete route/site/travel choice per region |
| `porto-capability:board-map-pressure-view` | Board map pressure view | topology, chokepoints, reach, failure modes as data |
| `porto-capability:scenario-assumption-card` | Scenario assumption card | season, mode, capacity, open/closed routes |
| `porto-capability:rally-scenario-boundary` | RALLY boundary | route-cost scenarios after inputs stabilize |
| `porto-capability:downstream-question-index` | Question index | indexed CERES/BANISH/QUEST/TIGRIS questions |

## Repeated rubric gaps

1. Topology clarity: node-edge, area adjacency, route network, connector, or
   hybrid facility network.
2. Route-cost readiness split into input completeness and output reproducibility.
3. Consumer packet readiness for exportable Markdown/JSON evidence packets.
4. Source custody with claim-level custody and generated/provisional distinction.
5. Assumption-set quality for season, mode, capacity, and route availability.
6. Controlled vocabulary consequence: terrain/climate tags state operational
   effect.
7. Boundary integrity for PORTO/CERES/RLINE/game ownership separation.
8. Failure-mode coverage: bottlenecks, closures, fragile single-route
   dependencies, and bypasses.
