# FAUNA membership and acceptance

This host-owned record points to the [project entry point](../fauna/README.md) and
retains the project's own review and verification responsibilities.

| Requirement | Fixture and exact steps | Expected outcome | Observed outcome and evidence |
|---|---|---|---|
| One useful task | Run fauna-cli validate on fixtures/seed-fauna.json as in the README. | The seed is accepted and its records remain identifiable. | The seed returned an empty findings array. |
| One failure and recovery | Try an absent fixture path and then rerun against the documented seed. | The missing input is reported and the corrected seed is evaluated. | The absent fixture returned exit 1 with an OS missing-file diagnostic. The seed replay returned the original empty array. |

Tested revision: CANON `3258368bbdaca141ed9403093d7bebee6eaea728`, project tree `bf7304e199f6b435b9753dce44881ef21904d738`.
Reviewer and review date: Automated portfolio replay on Windows, 2026-12-15.
Decision and open evidence: The documented native fixture and its failure path were replayed.
