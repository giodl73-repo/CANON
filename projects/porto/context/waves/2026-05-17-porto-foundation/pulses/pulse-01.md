# Pulse 01 - Repo foundation and intake

## Goal

Create the initial PORTO repo scaffold and make it ready for TRACKER integration
as a Knowledge Systems submodule.

## Tasks

- Add README and product plan.
- Add wave and phase records.
- Add repo-local wave, pulse, and research skills.
- Record validation commands.
- Update TRACKER with submodule placement and dependency intake.

## Validation

```powershell
git grep -n "PORTO" -- README.md PRODUCT_PLAN.md context\waves\PHASES.md
git status --short
```

## Done when

PORTO has an initial commit pushed to `giodl73-repo/PORTO`, and TRACKER records
the submodule pointer plus intake notes.

