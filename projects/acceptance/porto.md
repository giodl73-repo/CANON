# PORTO membership and acceptance

This host-owned record points to the [project entry point](../porto/README.md) and
retains the project's own review and verification responsibilities.

| Requirement | Fixture and exact steps | Expected outcome | Observed outcome and evidence |
|---|---|---|---|
| One useful task | Run scripts/validate-provisional-custody.ps1 with its documented default input. | The command reports the route package's provisional custody posture. | The default custody report accepted 12 records with zero findings. |
| One failure and recovery | Run the documented invalid-routes fixture, then return to the default. | The invalid route is distinguishable from the default custody result. | The invalid route fixture returned exit 1 and four findings, including missing-custody-note. The default replay reproduced its original result. |

Tested revision: CANON `3258368bbdaca141ed9403093d7bebee6eaea728`, project tree `19ff78a7011ab9235a80a53de151f1f0d934caa2`.
Reviewer and review date: Automated portfolio replay on Windows, 2026-12-15.
Decision and open evidence: The documented native fixture and its failure path were replayed.
