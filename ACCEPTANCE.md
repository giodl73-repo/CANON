# CANON acceptance record

CANON provides stable identity, alias, and continuity records with evidence
references. The [project index](projects/README.md) leads readers to each
domain project. FLORA provides a representative browser workflow using
bundled synthetic data. Domain interpretation and source custody stay with
the owning project under the [integration contract](PROJECT_INTEGRATION.md).

## Verification

| Requirement | Fixture and exact steps | Expected outcome | Observed outcome and evidence |
| --- | --- | --- | --- |
| One useful task | Open [FLORA](https://giodl73-repo.github.io/CANON/flora/) from the launcher and on its standalone route at mobile width. Use the keyboard to check **Synthetic plant records**. | The native engine accepts the fixture and the downloaded report matches the displayed result. | Chromium reported zero errors and warnings. The report download matched the native result. See [FLORA acceptance](projects/acceptance/flora.md). |
| One failure and recovery | Load the bundled duplicate-plant example and check it. Restore and recheck **Synthetic plant records**. | Changing input disables the stale report. Validation reports `duplicate_plant_id`. Corrected input restores the original download. | The expected finding appeared and the recovered report matched the initial bytes. See [FLORA acceptance](projects/acceptance/flora.md). |
| Delivery-specific check | Inspect the [public FLORA receipt](https://giodl73-repo.github.io/CANON/flora/build.json) and compare its source tree to `git rev-parse HEAD:projects/flora` at the tested revision. | The receipt identifies the reviewed CANON revision and FLORA tree. | The public receipt matched the revision and project tree after the [Pages run](https://github.com/giodl73-repo/CANON/actions/runs/49158160139). |

Tested revision: CANON `8a1f63015532f7edcbda6eab59b99d39103f4a6b`.

Environment and tool versions: Chromium with Playwright 1.63.0 at 390 by 844 CSS pixels. The receipt records Rust 1.95.0 and wasm-bindgen 0.2.127.

Reviewer and review date: Automated portfolio verification, 2026-12-13.

Decision and open evidence: The FLORA journey and report recovery passed. This evidence covers the structural validation of the bundled fixtures. Project release qualifications follow the integration contract.
