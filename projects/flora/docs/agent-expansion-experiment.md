# FLORA Agent Expansion Experiment

## Goal

Use agents to expand FLORA from a seed plant-life schema into **50-100 candidate
capability systems** while improving the rubric after each batch.

## Batch contract

Each agent batch proposes 10-20 candidate systems. Every candidate must include:

| Field | Requirement |
|---|---|
| Capability id | Stable `flora-capability:*` id. |
| Plant pressure | Growth, harvest, dormancy, blight, succession, soil, fuel, medicine, fiber, invasive spread, or regeneration debt. |
| Consumer fit | At least one BANISH, CERES, PORTO, LUCIA, or CANON use. |
| Rubric delta | Which FLORA rubric axis the capability improves. |
| Non-goal | What repo should own the adjacent mechanics or interpretation. |

## First 10 capability lanes

1. Orchard aging and inheritance.
2. Coppice timing and fuel scarcity.
3. Blight spread and quarantine.
4. Crop rotation and soil exhaustion.
5. Medicinal herb timing.
6. Fiber plant processing.
7. Invasive plant pressure.
8. Forest succession after fire.
9. Wetland reeds, water, and vector habitat.
10. Sacred grove protection and restitution planting.

## Rubric improvement loop

After each batch, update [`QUALITY_RUBRIC.md`](..\QUALITY_RUBRIC.md) only when
the new candidates expose a repeated scoring gap. Do not add axes for one-off
ideas.
