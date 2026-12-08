# R1 Review - PORTO Product Plan

Artifact: `PRODUCT_PLAN.md`  
Date: 2026-05-17  
Reviewers: PORTO panel + editorial

## Verdict

**Pass for foundation scaffold; hold downstream adoption until P2 fixes are
addressed in the next pulses.**

The plan has the right product boundary: PORTO is place/route evidence, not a
game engine, GIS product, procedural generator, or CERES economy clone. The main
gap is that the next pulses need sharper acceptance criteria before CERES or game
repos consume outputs.

## Panel findings

| ID | Reviewer | Severity | Finding |
|---|---|---|---|
| R1-P1 | Place Cartographer | P2 | "Place" is listed as a core object, but the plan does not yet require minimum fields such as type, scale band, approximate location, region membership, or confidence. Pulse 2 should define these fields. |
| R1-P2 | Route Logistician | P2 | Route-cost evidence is named but not bounded. Pulse 5 should say which variables enter the first route-cost report: mode, distance, terrain friction, seasonal modifier, capacity/risk, and output units. |
| R1-P3 | Terrain Climatologist | P2 | Climate and terrain are product claims, but the first wave does not yet require a small controlled vocabulary. Pulse 2 should define terrain and seasonality vocabularies before the seed region is authored. |
| R1-P4 | Game Systems Adapter | P3 | Consumer list is good. The plan should keep game-specific adapters downstream by documenting example outputs instead of mechanics. |
| R1-P5 | Source Custodian | P2 | PROOF/CROP/PEBBLE/FLETCH are staged correctly, but PORTO needs an explicit "hand-authored seed region has provisional custody" rule until real sources are backfilled. |
| R1-P6 | CERES Consumer | P2 | The CERES bridge pulse should test one concrete industry-location question, such as whether a forge's input/customer reach changes across two routes. |
| R1-E1 | Scope Keeper | Pass | The non-goals are clear and keep PORTO out of GIS, procedural generation, encounter content, and CERES economics. |
| R1-E2 | Validation Editor | P2 | The current validation command only proves the scaffold names PORTO. Pulse 2 onward need artifact-specific checks, even if they start as Markdown completeness checks. |
| R1-A1 | Dependency Memory | P2 | PORTO should account for RLINE's general facilities layer before defining facility-like objects. PORTO may place and constrain facilities, but reusable facility primitives should stay aligned with RLINE. |

## Required next-pulse fixes

1. Add a schema sketch with required place, route, terrain, climate, and access
   fields.
2. Add a seed-region acceptance checklist: 3-5 places, at least 4 route edges,
   at least 2 terrain classes, at least 1 seasonal constraint, and one CERES
   industry bridge example.
3. Define a provisional source-custody rule for hand-authored seed data.
4. Replace generic validation with pulse-specific checks as soon as schema files
   exist.
5. Check RLINE's general facility primitives before adding any PORTO facility
   schema; document whether PORTO reuses, references, or defers that layer.

## Recommendation

Proceed with Pulse 2, **Schema sketch**, before adding any simulator or publisher
code. The schema should be small enough to hand-author and strict enough that a
route-cost report can be validated later.

