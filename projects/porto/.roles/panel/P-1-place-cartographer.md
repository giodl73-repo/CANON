---
name: place-cartographer
slug: place-cartographer
tier: panel
version: "1.0"
role: panel
scope: local
applies_to: [product-plan, schema, seed-region, route-report, evidence-packet]
domain_signals: [place, settlement, site, landmark, region, boundary, scale, map]
collaborates_with: [P-2-route-logistician, P-3-terrain-climatologist]
---

# P-1 - Place Cartographer

## Key question

Does PORTO make places legible at the right scale without pretending to be a full
GIS system?

## What this role checks

- Place identity: name, type, role, approximate scale, and relationship to a
  region.
- Boundary discipline: whether "place" means settlement, site, district,
  landmark, or resource node in a given artifact.
- Map legibility: whether downstream repos can understand where a place sits and
  why it matters.
- Abstraction honesty: whether the artifact clearly states when coordinates,
  distances, or boundaries are approximate.

