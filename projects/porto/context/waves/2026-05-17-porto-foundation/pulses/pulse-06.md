# Pulse 06: FLETCH registry seed

## Goal

Publish the first PORTO-owned FLETCH registry for the Ash Vale place, route,
access, and CERES bridge assets.

## Change

- Added `.fletch\registries\porto-ash-vale-assets.json`.
- Registered the Ash Vale region README, places, routes, access profiles, and
  CERES bridge as repo-owned local file assets.

## Validation

```powershell
git grep -n "route_id:" -- regions\ash-vale\routes.md
fletch registry validate --file .fletch\registries\porto-ash-vale-assets.json
```
