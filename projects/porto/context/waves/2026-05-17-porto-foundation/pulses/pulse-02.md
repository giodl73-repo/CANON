# Pulse 02 - Schema sketch

## Goal

Define the first PORTO schema contracts for places, routes, terrain/climate,
access profiles, source custody, and RLINE facility alignment.

## Tasks

- Add `schemas\README.md`.
- Add required and optional fields for places.
- Add required and optional fields for routes.
- Add terrain, climate, and seasonality vocabularies.
- Add access-profile schema.
- Add source-custody states for provisional seed-region data.
- Add RLINE facility-alignment boundary before any PORTO facility primitive.

## Validation

```powershell
git grep -n "required" -- schemas\place.md schemas\route.md schemas\access-profile.md schemas\source-custody.md schemas\facility-alignment.md
git grep -n "terrain_class" -- schemas\terrain-climate.md schemas\route.md
git grep -n "RLINE" -- schemas\facility-alignment.md PRODUCT_PLAN.md README.md
```

## Done when

The schema sketch names all required fields needed for the first seed region and
records that PORTO will not define facility primitives until RLINE alignment is
resolved.

