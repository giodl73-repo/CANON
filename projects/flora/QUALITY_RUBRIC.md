# FLORA Quality Rubric

Score each promoted FLORA artifact 0-4 on each axis. A fixture is ready for
downstream prototype use only when every axis is at least 3.

| Axis | 0 | 2 | 4 |
|---|---|---|---|
| Growth pressure | Plants are scenery. | Plant resources are named. | Growth, harvest, dormancy, blight, regeneration, or succession changes the decision. |
| Habitat grounding | Habitat is absent. | A climate, soil, or place is named. | Water, soil, terrain, season, settlement edge, or route reach constrains plant behavior. |
| Use/threat specificity | Plant value is generic yield. | One use or threat is named. | Food, fuel, timber, medicine, fiber, dye, soil repair, blight, or invasive pressure creates tradeoffs. |
| Downstream boundary | FLORA owns everything. | Downstream users are named. | FLORA keeps plant evidence separate from BANISH rules, CERES economics, PORTO maps, LUCIA interpretation, and CANON identity. |
| Evidence readiness | No source or fixture support. | Seed evidence exists. | Evidence refs, ids, and fixture records can be validated and packed downstream. |

## BANISH nature-rite gamepack gate

The BANISH nature-rite pack should score **3+** on FLORA's growth/succession axis
before a game moves from scenario pack to prototype planning. The gate is passed
when plant life is not generic yield: it must change a player's growth,
regeneration, blight, soil, fuel, medicine, fiber, or succession decision.

Validation:

```powershell
cargo run -p flora-cli -- validate fixtures\consumers\banish-nature-rite-gamepack.json
```
