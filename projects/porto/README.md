# PORTO

Place, route, terrain, and travel-cost knowledge for game worlds.

PORTO is a Knowledge Systems repo. It is not a game engine, map renderer, GIS
product, or logistics simulator by itself. It owns the grounded place-and-route
evidence that downstream systems can adapt into play: where settlements sit,
what terrain and climate permit, which routes connect them, how costly movement
is, and which supply risks make local industries fragile.

## Product thesis

Game worlds need more than a static atlas. They need a practical portolan: a
route-aware knowledge base that explains access, distance, terrain friction,
seasonality, chokepoints, and settlement reach.

PORTO supports CERES first. CERES can say whether a forge, bakery, loom, market,
or civic workshop works economically; PORTO says where it can work and what
movement constraints shape its inputs, customers, and failure modes.

## First consumers

| Consumer | Use |
|---|---|
| CERES | Add place, route, climate, terrain, and supply-access constraints to local-production industries. |
| BANISH | Ground survival pressure, winter access, settlement isolation, and route failure. |
| QUEST | Provide campaign-region travel costs, route risk, and settlement reach. |
| TIGRIS/HUNT/AMAZE | Reuse route and place packets where geography, movement, or site constraints matter. |
| TRACKER | Track PORTO as a Knowledge Systems submodule and future source-corpus publisher. |

## Initial scope

1. Define the place, route, terrain, climate, and access schema.
2. Build a small hand-authored seed region with settlements and connecting
   routes.
3. Add deterministic route-cost calculations suitable for evidence packets.
4. Emit portable Markdown/JSON artifacts for CERES and game repos.
5. Decide which shared systems are required: PROOF/CROP/PEBBLE/FLETCH for
   source custody and publishing, RLINE `rfacility-core` for general facility primitives, and
   possibly RALLY for deterministic route scenarios once there is an executable
   simulator.

## Non-goals

- PORTO does not replace CERES economics.
- PORTO does not duplicate RLINE's `rfacility-core` facility primitives; it
  places and constrains facilities in regions and routes.
- PORTO does not own game mechanics, encounter tables, or campaign writing.
- PORTO does not require real GIS precision in the first wave.
- PORTO does not become the canonical source for private playtest or customer
  details.
- PORTO does not depend on out-of-tree checkouts; it is managed as a TRACKER
  submodule at `repos\knowledge-systems\porto`.

## First validation

PORTO uses [`QUALITY_RUBRIC.md`](QUALITY_RUBRIC.md) to score region, route,
access, custody, facility-alignment, and downstream-consumer readiness before an
artifact is promoted beyond a draft seed.

The first agent-driven capability expansion run is recorded in
[`docs\capability-expansion.md`](docs\capability-expansion.md).

```powershell
.\scripts\validate-provisional-custody.ps1
.\scripts\validate-provisional-custody.ps1 -Path fixtures\proof-depth\invalid-routes.md
git grep -n "PORTO" -- README.md PRODUCT_PLAN.md context\waves\PHASES.md
```

See [`docs\proof-depth.md`](docs\proof-depth.md) for the accepted Ash Vale
custody proof and its structured failure fixture. Deterministic route-cost
semantics remain a separate product decision.

## License

PORTO uses separate licenses for software and content. Source code,
executable scripts, tests, configuration, and ordinary software
documentation are MIT-licensed (copyright Gio Della-Libera). Original
non-software content is licensed CC BY-NC 4.0 (copyright Gio Della-Libera);
commercial use of that content requires separate written permission.
Third-party material remains under its own terms.
See [LICENSE](./LICENSE) for the complete notice.
