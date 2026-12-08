# Board-Game Map Systems for PORTO Rubric Scoring

Decision supported: how PORTO should score map, route, terrain, access, and
facility-alignment artifacts when downstream consumers are board games, campaign
games, or simulation-heavy game worlds.

## Research question

Which board-game map system patterns should inform PORTO's quality rubric, and
how should those patterns change scoring expectations for regions such as Ash
Vale?

## Local evidence inventory

- PORTO's rubric scores eight elements: place definition, route definition,
  terrain/climate, access profile, source custody, facility alignment, route-cost
  readiness, and consumer usefulness (`QUALITY_RUBRIC.md` lines 22-42).
- PORTO schemas require places, routes, terrain/climate, access profiles, source
  custody, and facility alignment (`schemas\README.md` lines 11-20), with
  invariants for region membership, route endpoints, terrain classes, and access
  profiles (`schemas\README.md` lines 22-32).
- RALLY's board-game primitive survey already found that spatial boards need
  neutral grid/area helpers while product repos keep maps, adjacency policy, and
  conflict rules (`dependency-systems\rally-boardgame-primitive-survey.md`
  lines 56-71).
- TIGRIS identifies a 150-game reviewed board-game corpus as local evidence for
  design-space analysis (`repos\games-design\tigris\README.md` lines 75-79).

## External source inventory

- CATAN's rules page is the official rulebook index for the base game and
  expansions, making it a suitable source for treating hex/terrain/resource
  claims as rulebook-owned rather than PORTO-owned policy:
  <https://www.catan.com/understand-catan/game-rules>.
- Days of Wonder describes Ticket to Ride as claiming railway routes between
  cities and building continuous paths, a clean route-network archetype:
  <https://www.daysofwonder.com/ticket-to-ride/>.
- Z-Man's Pandemic page lists the board, city cards, infection cards, disease
  cubes, and research stations, and describes players traveling the globe while
  outbreaks and epidemics spread disease pressure:
  <https://www.zmangames.com/en/games/pandemic/>.
- Roxley's Brass: Birmingham page highlights dynamic board setup, canal/rail
  scoring, and new industry types, making it a strong facility-plus-network
  archetype: <https://roxley.com/products/brass-birmingham>.

## Findings

### PORTO-BGM-01: Board-game maps are not one shape; score the governing topology

Sources:
- RALLY survey: Tikal, Tigris & Euphrates, and Scythe show recurring spatial
  board needs, but maps and adjacency policy remain product-owned
  (`dependency-systems\rally-boardgame-primitive-survey.md` lines 56-71).
- Ticket to Ride publisher page: route claiming between cities and continuous
  paths (<https://www.daysofwonder.com/ticket-to-ride/>).

Observed constraint: board-game maps commonly appear as route networks, grids,
hex/area adjacency maps, or hybrid economy networks. A PORTO artifact should not
receive high route/access scores merely for drawing a map; it must name which
topology governs movement, supply, or risk.

Implication for PORTO: Route definition and access profile scores of 3-4 should
require explicit topology language: node-edge route, area adjacency, hex terrain,
regional connector, or facility network.

Confidence: high.

### PORTO-BGM-02: Route edges score higher when they expose cost, capacity, and blocking

Sources:
- Tikal is scored locally as a canonical spatial-interaction case because hex
  jungle growth, worker adjacency, camp placement, and vertical temple
  competition all affect play (`repos\games-design\tigris\games\0013-tikal\tierA-stakes.md`
  lines 87-91).
- PORTO route records already include travel mode, distance band, terrain class,
  seasonality, capacity band, risk tags, and custody notes
  (`regions\ash-vale\routes.md` lines 19-34).

Observed constraint: route quality is not just endpoint validity. Board games
turn routes into pressure by making routes consume actions, capacity, cards,
workers, time, or seasonal opportunity.

Implication for PORTO: Route definition scores above 2 should require at least
one explicit pressure variable: capacity, seasonal degradation, closure risk,
action cost, toll, bottleneck, or route-cost input.

Confidence: high.

### PORTO-BGM-03: Terrain and climate need mechanical consequences, not flavor

Sources:
- CATAN's official rules index anchors the board in terrain/landscape rulebooks
  rather than generic scenery (<https://www.catan.com/understand-catan/game-rules>).
- Ash Vale routes already connect terrain classes to risks such as mud, flood,
  winter closure, steep grade, and weather exposure (`regions\ash-vale\routes.md`
  lines 27-33, 78-84, 94-101).

Observed constraint: terrain matters when it changes resource production,
movement effort, seasonal access, or site viability. A board-game map that uses
terrain only as art should not drive PORTO scoring upward.

Implication for PORTO: Terrain/climate scores of 3-4 should require a stated
effect on movement, supply, access, resource extraction, facility siting, or
player risk.

Confidence: high.

### PORTO-BGM-04: Access profiles should summarize reachable opportunity, not raw adjacency

Sources:
- Pandemic's publisher page describes travel across the globe under outbreak and
  epidemic pressure, with board/city/infection components listed as core
  contents (<https://www.zmangames.com/en/games/pandemic/>).
- Ash Vale access profiles summarize route sets, reachable places, supply
  burden, customer reach, and risk summaries (`regions\ash-vale\access-profiles.md`
  lines 17-30, 48-60).

Observed constraint: adjacency is only the start. Game systems care about
reachable opportunity under pressure: who can be reached, what fails in bad
conditions, and which routes carry the burden.

Implication for PORTO: Access profile scores above 2 should require a named
assumption set plus downstream implication, not just a list of neighboring
places.

Confidence: high.

### PORTO-BGM-05: Facility/economy maps need a hard boundary between PORTO, CERES, and RLINE

Sources:
- Brass: Birmingham's publisher page identifies canal/rail scoring, dynamic board
  setup, and industry types as core map/economy features
  (<https://roxley.com/products/brass-birmingham>).
- Puerto Rico's local TIGRIS analysis identifies conversion-chain depth through
  plantations, colonists, buildings, goods, and VP (`repos\games-design\tigris\games\0006-puerto-rico\tierA-stakes.md`
  lines 72-76).
- PORTO's Ash Vale bridge explicitly says PORTO owns route reliability and access
  burden, CERES owns forge economics, and RLINE owns reusable facility primitives
  (`regions\ash-vale\ceres-bridge.md` lines 36-41).

Observed constraint: board games often merge map, industry, conversion, and
scoring into one rule system. PORTO should not copy that merger into the
portfolio architecture.

Implication for PORTO: Facility-alignment scores of 4 should require the artifact
to identify facility references, economic claims, and game mechanics as separate
owned layers.

Confidence: high.

### PORTO-BGM-06: Consumer usefulness must be scored by downstream question fit

Sources:
- Scythe's local TIGRIS analysis treats board/resource presence and asymmetric
  factions/mats as a major source of emergent variation
  (`repos\games-design\tigris\games\0005-scythe\tierA-stakes.md` lines 78-86).
- Ash Vale's CERES bridge asks whether a shared forge is more viable at Hillkiln
  or Riverford after access profiles are considered
  (`regions\ash-vale\ceres-bridge.md` lines 3-20).

Observed constraint: high-quality board-game maps support decisions. A PORTO map
should earn consumer-usefulness points when it answers a concrete downstream
question: route choice, site choice, market access, winter failure, or pressure
loop.

Implication for PORTO: Consumer usefulness scores of 3-4 should name at least one
consumer and a concrete decision the artifact informs.

Confidence: high.

## Recommendations

### Adopt now

- Add board-game map scoring guidance to PORTO's rubric: topology, pressure
  variables, mechanical terrain consequences, assumption-bound access profiles,
  and layer boundaries.
- Use an explicit scorecard for Ash Vale before treating it as anything beyond a
  provisional seed.

Expected validation:

```powershell
git grep -n "PORTO-BGM" -- research\board-game-map-rubric-analysis.md
git grep -n "Total score" -- regions\ash-vale\rubric-scorecard.md
```

### Prototype behind a compatibility boundary

- Prototype route-cost reports that can express board-game-friendly costs:
  action points, travel days, supply burden, closure risk, and capacity.
- Prototype a board-game export view only after route-cost inputs are stable.

Expected validation: a deterministic route-cost checklist or command in PORTO
Pulse 5.

### Reject or defer

- Do not import board-game scoring, victory points, conflict rules, role actions,
  or player mechanics into PORTO.
- Do not treat publisher-style map flavor as source custody. PORTO still needs
  explicit provisional, cited, derived, or generated status.
