# GENES membership and acceptance

This host-owned record points to the [project entry point](../genes/README.md) and
retains the project's own review and verification responsibilities.

| Requirement | Fixture and exact steps | Expected outcome | Observed outcome and evidence |
|---|---|---|---|
| One useful task | Run the documented genes-cli validation on fixtures/seed-genes.json. | The seed kinship records pass validation. | The seed returned an empty findings array. |
| One failure and recovery | Run the documented fixtures/bad-genes.json example, then return to the seed. | The bad fixture yields diagnostics and the seed can be validated again. | The bad fixture returned exit 1 and reported unknown_subject_ref. The seed replay returned the original empty array. |

Tested revision: CANON `3258368bbdaca141ed9403093d7bebee6eaea728`, project tree `29519e665a853dcd22b58da1b602a56e6321a9df`.
Reviewer and review date: Automated portfolio replay on Windows, 2026-12-15.
Decision and open evidence: The documented native fixture and its failure path were replayed.
