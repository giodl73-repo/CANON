# RITE membership and acceptance

This host-owned record points to the [project entry point](../rite/README.md) and
retains the project's own review and verification responsibilities.

| Requirement | Fixture and exact steps | Expected outcome | Observed outcome and evidence |
|---|---|---|---|
| One useful task | Run rite-cli validate on fixtures/seed-rite.json as documented. | The seed ritual and calendar fixture is accepted. | The seed returned an empty findings array. |
| One failure and recovery | Try an absent fixture path, then restore the documented seed. | The corrected run validates the intended ritual fixture. | The absent fixture returned exit 1 with an OS missing-file diagnostic. The seed replay returned the original empty array. |

Tested revision: CANON `3258368bbdaca141ed9403093d7bebee6eaea728`, project tree `dfaf207bd22e8fcb23d5a9b24f56feee4a63b252`.
Reviewer and review date: Automated portfolio replay on Windows, 2026-12-15.
Decision and open evidence: The documented native fixture and its failure path were replayed.
