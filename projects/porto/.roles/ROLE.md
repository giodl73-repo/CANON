# PORTO Review Organization

PORTO reviews protect the boundary between grounded place evidence and downstream
game mechanics. The panel asks whether PORTO can describe where things are, how
they connect, what movement costs, and what risks or constraints matter without
becoming a GIS product, a procedural map generator, or a game-specific content
engine.

## Panel

| ID | Role | Lens |
|---|---|---|
| [P-1](panel/P-1-place-cartographer.md) | Place Cartographer | Place identity, scale, boundaries, map legibility |
| [P-2](panel/P-2-route-logistician.md) | Route Logistician | Travel cost, access, chokepoints, supply burden |
| [P-3](panel/P-3-terrain-climatologist.md) | Terrain Climatologist | Terrain, climate, seasonality, environmental friction |
| [P-4](panel/P-4-game-systems-adapter.md) | Game Systems Adapter | Usable evidence for games without mechanic ownership |
| [P-5](panel/P-5-source-custodian.md) | Source Custodian | Source custody, provenance, publisher readiness |
| [P-6](panel/P-6-ceres-consumer.md) | CERES Consumer | Industry-location constraints and CERES bridge fit |

## Editorial

| ID | Role | Lens |
|---|---|---|
| [E-1](editorial/E-1-scope-keeper.md) | Scope Keeper | Non-goals, artifact boundaries, repo placement |
| [E-2](editorial/E-2-validation-editor.md) | Validation Editor | Concrete acceptance criteria and repeatable checks |

## Review order

1. Use the full panel for product plans, schemas, seed-region plans, and CERES
   bridge artifacts.
2. Use the Scope Keeper before accepting any expansion into game mechanics,
   procedural generation, or full GIS behavior.
3. Use the Validation Editor before promoting a schema, route-cost model, or
   publisher/export contract.

## Output

Reviews land in `reviews/` and should name findings by severity:

| Severity | Meaning |
|---|---|
| P1 | Blocks adoption because the artifact violates a boundary or cannot be validated. |
| P2 | Should fix before relying on the artifact downstream. |
| P3 | Useful refinement that can wait. |

