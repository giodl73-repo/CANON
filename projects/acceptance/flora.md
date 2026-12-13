# FLORA membership and acceptance

This host-owned record points to the [project entry point](../flora/README.md) and
retains the project's own review and verification responsibilities.

| Requirement | Fixture and exact steps | Expected outcome | Observed outcome and evidence |
|---|---|---|---|
| One useful task | From `projects/flora`, run `cargo run --locked -p flora-cli -- validate fixtures/seed-flora.json`. | The validator accepts the seed plant and landscape records. | Exit 0 and an empty findings array. Both documented BANISH consumer fixtures also returned empty findings. |
| One failure and recovery | Run the same command against `fixtures/absent-fixture.json`, then rerun against the documented seed. | The validator reports the missing file and accepts the seed after correction. | Exit 1 with a file-not-found diagnostic, then exit 0 and an empty findings array. |
| Browser workbench and exact report | Open FLORA in NETWORK, then open the standalone workbench at 390 CSS pixels. After the Rust engine starts, use the keyboard to check Synthetic plant records. | Zero native errors and warnings, with a download identical to the displayed native report. | Passed in the live Chromium run. |
| Browser failure and recovery | Load the bundled duplicate-plant example, check it, then restore and check the synthetic plant records. | Changing input disables the stale report. The duplicate raises `duplicate_plant_id`. Restoring valid input restores the original report bytes. | Passed in the live Chromium run. |

Tested revision: CANON `f4f36e4f498762165d4492f149814cea1c9bdad3`.
The [public build receipt](https://giodl73-repo.github.io/CANON/flora/build.json)
reports source tree `ee26f71b710a589bd03b98252e17a4bc75289ee8`, matching
`projects/flora` at that revision. The receipt records Rust 1.95.0 and
wasm-bindgen 0.2.127 for the deployed build.

Reviewer and review date: Automated portfolio check, 2026-12-13.
Environment and tool versions: Chromium with Playwright 1.63.0 at 390 by
844 CSS pixels. Reproduce from TRACKER with
`node scripts/check-workbench-ux.cjs <path-to-playwright>`.
Decision and open evidence: `cargo fmt --check` and `cargo test --locked`
passed, including five tests. The fixture checks establish structural record
validation within FLORA's published interpretation boundary.
