# STORM membership and acceptance

This host-owned record points to the [project entry point](../storm/README.md) and
retains the project's own review and verification responsibilities.

| Requirement | Fixture and exact steps | Expected outcome | Observed outcome and evidence |
|---|---|---|---|
| One useful task | Run storm-cli validate on fixtures/seed-storm.json as documented. | The seed hazard fixture is accepted. | The seed returned an empty findings array. |
| One failure and recovery | Run fixtures/fail-unknown-weather-system.json, then rerun the seed. | The unknown weather-system diagnostic and seed result are distinguishable. | The bad fixture returned exit 1 and reported unknown_weather_system. The seed replay returned the original empty array. |

Tested revision: CANON `3258368bbdaca141ed9403093d7bebee6eaea728`, project tree `1a6c77e5251f0265f20feed97978694d3a0843a4`.
Reviewer and review date: Automated portfolio replay on Windows, 2026-12-15.
Decision and open evidence: The documented native fixture and its failure path were replayed.
