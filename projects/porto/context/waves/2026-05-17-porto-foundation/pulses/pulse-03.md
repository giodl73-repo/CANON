# Pulse 03 - Seed region

## Goal

Author the first PORTO seed region so schema fields can be tested against a
small, hand-authored place-and-route corpus.

## Tasks

- Add `regions\README.md`.
- Add the provisional `ash-vale` seed region.
- Author 3-5 places.
- Author at least 4 route edges.
- Include at least 2 terrain classes and 1 seasonal constraint.
- Add access profiles with source-custody notes.
- Add one CERES bridge question using PORTO access evidence.

## Validation

```powershell
git grep -n "place_id:" -- regions\ash-vale\places.md
git grep -n "route_id:" -- regions\ash-vale\routes.md
git grep -n "access_profile_id:" -- regions\ash-vale\access-profiles.md
git grep -n "wet_winter_degraded\|spring_flood_risk\|winter_closure_risk" -- regions\ash-vale\routes.md
git grep -n "CERES\\|rfacility-core\\|provisional" -- regions\ash-vale\README.md regions\ash-vale\ceres-bridge.md regions\ash-vale\access-profiles.md
```

## Done when

The seed region passes the foundation acceptance checklist and remains clearly
marked as provisional hand-authored data.
